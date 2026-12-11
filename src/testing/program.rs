//! The one way a test writes a program it then runs.
//!
//! This file is compiled twice and holds nothing but [`write_program`]: into
//! the library's unit tests through `src/testing/mod.rs`, which only exists
//! under `#[cfg(test)]`, and into the integration tests through a `#[path]`
//! in `tests/common/mod.rs`. `tests/` reaches into `src/` and never the other
//! way round, and neither copy of the reasoning can drift from the other.

use std::io::Write as _;
use std::path::Path;

/// Writes `body` to `path` and makes it executable (mode 0755), leaving no
/// descriptor open for writing on that file in this process.
///
/// On Linux a file cannot be executed while any process holds it open for
/// writing (`ETXTBSY`, "Text file busy"). A test binary runs its tests on
/// several threads: when one writes a program with `std::fs::write` and
/// another forks meanwhile, the child inherits the descriptor and holds it
/// until its `exec` closes it, and running the program in that window
/// fails. So the text goes through a `cat` child process: the only
/// descriptor ever open for writing on `path` lives in that process, which
/// has exited once this returns. The pipe that feeds it is open for writing
/// here, but a pipe is not the program. Measured by `tests/written_program.rs`
/// for the integration tests, and by `src/testing/mod.rs` for the unit tests.
///
/// Every test that writes a program and then runs it, or has nunki or git
/// run it, writes it through here.
#[cfg(unix)]
#[allow(dead_code)]
pub fn write_program(path: impl AsRef<Path>, body: impl AsRef<[u8]>) {
    let path = path.as_ref();
    use std::os::unix::fs::PermissionsExt;
    use std::process::{Command, Stdio};
    let mut cat = Command::new("/bin/sh")
        .args(["-c", "exec /bin/cat > \"$1\"", "sh"])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("cannot start /bin/sh to write {}: {e}", path.display()));
    let mut stdin = cat.stdin.take().expect("stdin was piped just above");
    stdin
        .write_all(body.as_ref())
        .unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
    drop(stdin);
    let status = cat.wait().unwrap();
    assert!(
        status.success(),
        "writing {} failed: {status}",
        path.display()
    );
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}
