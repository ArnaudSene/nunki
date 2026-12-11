//! What the library's unit tests share. Compiled only under `#[cfg(test)]`.

mod program;

#[cfg(unix)]
pub(crate) use program::write_program;

/// A program written through [`write_program`] is never busy when it is run,
/// even while other threads of this binary fork.
///
/// Every unit test under `src/` builds into one binary, so this test's forks
/// fall on all of them: it is kept as small as still goes red when the helper
/// is a plain `std::fs::write`. Linux only: macOS does not refuse to run a
/// file open for writing, so there it could not go red.
#[cfg(target_os = "linux")]
mod tests {
    /// `ETXTBSY` on Linux.
    const TEXT_FILE_BUSY: i32 = 26;

    #[test]
    fn a_program_written_for_a_unit_test_is_never_busy_when_run_at_once() {
        const THREADS: usize = 8;
        const PROGRAMS: usize = 100;
        let dir = tempfile::tempdir().expect("a temporary directory");
        let busy: usize = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..THREADS)
                .map(|t| {
                    let dir = dir.path();
                    scope.spawn(move || {
                        let mut busy = 0;
                        for n in 0..PROGRAMS {
                            let program = dir.join(format!("program-{t}-{n}"));
                            super::write_program(&program, "#!/bin/sh\nexit 0\n");
                            match std::process::Command::new(&program).status() {
                                Ok(status) => assert!(status.success(), "{status}"),
                                Err(e) if e.raw_os_error() == Some(TEXT_FILE_BUSY) => busy += 1,
                                Err(e) => panic!("running {}: {e}", program.display()),
                            }
                        }
                        busy
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|w| w.join().expect("a worker ran to its end"))
                .sum()
        });
        assert_eq!(
            busy,
            0,
            "{busy} of {} runs failed with ETXTBSY",
            THREADS * PROGRAMS
        );
    }
}
