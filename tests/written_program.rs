//! A program a test writes is never busy when it is run.
//!
//! On Linux a file cannot be executed while any process holds it open for
//! writing. When one thread of a test binary writes a program with
//! `std::fs::write` and another forks in the meantime, the child holds the
//! descriptor until its `exec`, and running the program in that window fails
//! with `ETXTBSY`. That is how
//! `a_rebuild_with_a_required_argument_unpinned_builds_and_says_what_stops_a_launch`
//! once failed on CI with `NoEngine("Text file busy (os error 26)")`.
//!
//! This file is a binary of its own on purpose: the race needs thousands of
//! forks beside the write, and that load must not fall on other tests. Linux
//! only: macOS does not refuse to run such a file, so there the test could
//! not go red.

#![cfg(target_os = "linux")]

mod common;

/// `ETXTBSY` on Linux.
const TEXT_FILE_BUSY: i32 = 26;

#[test]
fn programs_written_through_the_helper_are_never_busy_when_run_at_once() {
    const THREADS: usize = 8;
    const PROGRAMS: usize = 300;
    let dir = tempfile::tempdir().unwrap();
    let busy: usize = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..THREADS)
            .map(|t| {
                let dir = dir.path();
                scope.spawn(move || {
                    let mut busy = 0;
                    for n in 0..PROGRAMS {
                        let program = dir.join(format!("program-{t}-{n}"));
                        common::write_program(&program, "#!/bin/sh\nexit 0\n");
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
        workers.into_iter().map(|w| w.join().unwrap()).sum()
    });
    assert_eq!(
        busy,
        0,
        "{busy} of {} runs failed with ETXTBSY",
        THREADS * PROGRAMS
    );
}
