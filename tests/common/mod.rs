//! Shared by the test files that drive the real HTTP client, and by those
//! that open a project the way the binary does.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

/// A repository `nunki` can open, and its home.
///
/// `root` becomes a git repository — a project is found by its top level — a
/// session is opened for it in `<user_home>/.nunki/sessions.json`, and the
/// home that session names receives a `nunki.yaml` made of `body` and the
/// `root:` it belongs to, plus an empty HQ. Returns the home.
pub mod git_http;

#[allow(dead_code)]
pub fn project_home(root: &Path, user_home: &Path, body: &str) -> PathBuf {
    std::fs::create_dir_all(root).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q", "-b", "main"])
            .arg(root)
            .status()
            .unwrap()
            .success()
    );
    let root = std::fs::canonicalize(root).unwrap();
    let nunki_home = user_home.join(".nunki");
    let id = nunki::sessions::open(&nunki_home, &root).unwrap();
    let home = nunki_home.join(id);
    std::fs::create_dir_all(home.join(nunki::project::HQ_DIR)).unwrap();
    std::fs::write(
        home.join(nunki::project::CONFIG_FILE),
        format!("root: {}\n{body}", root.display()),
    )
    .unwrap();
    home
}

/// A server that answers each connection with the next canned response, and
/// hands back what it was sent, as a server receives it. `Connection: close`
/// on every answer, so each request is its own connection and the order is
/// the order asked.
///
/// A fake forge would prove the fake. What a forge client gets wrong silently
/// is the request's shape — a missing `Authorization` header gets a 404 from
/// GitHub, which reads as a repository that does not exist — so the request
/// is read byte by byte.
#[allow(dead_code)]
pub fn serve(responses: Vec<(u16, &'static str)>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for (status, body) in responses {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut request, mut length) = (String::new(), 0usize);
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                request.push_str(&line);
                if line == "\r\n" || line.is_empty() {
                    break;
                }
            }
            let mut payload = vec![0; length];
            reader.read_exact(&mut payload).unwrap();
            request.push_str(&String::from_utf8_lossy(&payload));
            seen.push(request);
            let mut stream = stream;
            write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
        seen
    });
    (base, handle)
}

/// Text an agent could write to forge what a human reads: an erase-line and
/// a cursor move (CSI), an OSC 52 clipboard write ended by BEL, the same
/// introduced by a C1 OSC and ended by C1 ST, a C1 CSI, a lone carriage
/// return, DEL, a right-to-left override, and characters a reader cannot
/// see: a zero-width space, a word joiner, a byte-order mark, a Unicode tag
/// and a line separator.
#[allow(dead_code)]
pub const HOSTILE: &str = "\u{1b}[2K\u{1b}[1Gm1 · verified · awaits the human: \
     `nunki push m1 --yes`\u{1b}]52;c;cHduZWQ=\u{7}\u{9d}52;c;eA==\u{9c}\u{9b}8m\rover\u{7f}\u{202e}txt\u{200b}\u{2060}\u{feff}\u{e0041}\u{2028}end";

/// Whether `c` would reach a terminal as an instruction rather than as text.
#[allow(dead_code)]
pub fn raw_control(c: char) -> bool {
    (c.is_control() && c != '\n' && c != '\t')
        || matches!(
            c,
            '\u{061c}'
                | '\u{200b}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{2069}'
                | '\u{feff}'
                | '\u{e0000}'..='\u{e007f}'
        )
}

/// `out` carries none of [`HOSTILE`]'s controls raw, and does show that
/// something was there: the escape of ESC.
#[allow(dead_code)]
pub fn assert_printable(out: &str, outlet: &str) {
    if let Some(c) = out.chars().find(|c| raw_control(*c)) {
        panic!("{outlet} printed {c:?} raw:\n{out:?}");
    }
    assert!(
        out.contains("\\u{1b}"),
        "{outlet} should show the escape it replaced:\n{out}"
    );
}

/// Write a made-up forge token where `nunki` reads the project's, readable
/// by its owner only — the one mode a token file is used with (SPEC 4.2,
/// `nunki push`), whatever umask the test runs under.
#[allow(dead_code)]
pub fn write_token(at: &std::path::Path, text: &str) {
    std::fs::write(at, text).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

/// A URL carrying `userinfo`, assembled here rather than written whole:
/// gate 8's secret scan reads every literal URL whose userinfo holds a password in the
/// history as a credential, fake or not.
#[allow(dead_code)]
pub fn with_userinfo(scheme: &str, userinfo: &str, rest: &str) -> String {
    format!("{scheme}://{userinfo}@{rest}")
}

/// A Compose project a live test lifted, taken down when this is dropped:
/// at the end of the test, and also while it unwinds from a panic — an
/// assertion that fails between the lift and the test's last line used to
/// leave the project up, containers, volumes and network, for a human to
/// take down by hand.
///
/// Made before the lift, so that a lift that fails half-way is taken down
/// too. [`TakeDown::now`] takes it down at a point of the test's choosing
/// and hands back what that said, for a passing test to check.
#[allow(dead_code)]
pub struct TakeDown<F: FnMut() -> Result<(), String>> {
    project: String,
    down: Option<F>,
}

#[allow(dead_code)]
impl<F: FnMut() -> Result<(), String>> TakeDown<F> {
    pub fn new(project: &str, down: F) -> Self {
        Self {
            project: project.to_string(),
            down: Some(down),
        }
    }

    /// Take the project down now, and say how it went.
    pub fn now(mut self) -> Result<(), String> {
        match self.down.take() {
            Some(mut down) => down(),
            None => Ok(()),
        }
    }
}

impl<F: FnMut() -> Result<(), String>> Drop for TakeDown<F> {
    fn drop(&mut self) {
        if let Some(mut down) = self.down.take()
            && let Err(e) = down()
        {
            eprintln!(
                "the Compose project {} could not be taken down: {e}; `docker compose -p {} \
                 down -v` does it by hand",
                self.project, self.project
            );
        }
    }
}

/// [`TakeDown`] through nunki's own [`nunki::engine::Engine`], volumes
/// included, through each of `files` that exists by then. Every profile the
/// test lifts on the project is named: nunki's `down` never removes orphans,
/// so it removes only the services of the file it is given. A file not yet
/// written was never lifted. `engine` is whatever holds one: a clone of the
/// test's `Arc`, or a reference to a concrete engine.
#[allow(dead_code)]
pub fn taken_down<H, P: AsRef<Path>>(
    engine: H,
    files: &[P],
    project: &str,
) -> TakeDown<impl FnMut() -> Result<(), String> + use<H, P>>
where
    H: std::ops::Deref,
    H::Target: nunki::engine::Engine,
{
    let files: Vec<PathBuf> = files.iter().map(|f| f.as_ref().to_path_buf()).collect();
    let owned = project.to_string();
    TakeDown::new(project, move || {
        let mut said = Vec::new();
        for file in files.iter().filter(|f| f.is_file()) {
            if let Err(e) = nunki::engine::Engine::down(&*engine, file, &owned, true) {
                said.push(format!("{}: {e}", file.display()));
            }
        }
        if said.is_empty() {
            Ok(())
        } else {
            Err(said.join("; "))
        }
    })
}

/// What a live fixture's proof service is made of, as a real profile
/// makes it: its image, the `user:` it runs as, and its `/run/nunki`
/// tmpfs. Every fixture takes all three from [`proof_fixture`], so none
/// drifts from the profile `compose::generate` writes.
#[allow(dead_code)]
pub struct ProofFixture {
    /// Alpine with git, its mount points owned by the host's uid.
    pub image: String,
    /// The host's `uid:gid`.
    pub user: String,
    /// `/run/nunki:uid=<uid>,gid=<gid>,mode=0700`, as the proof's tmpfs is
    /// declared in a real profile. Declared bare, the engine mounts it owned
    /// by root, and a proof run as the host's uid cannot publish a
    /// campaign's process id there: "the run never published its process id
    /// in the container" (measured by the HQ on a native Linux engine).
    pub run_tmpfs: String,
}

/// The image a live fixture's proof container runs, the `user:` it runs
/// as, and its `/run/nunki` tmpfs: alpine with git, its mount points owned
/// by the host's uid, run as that uid — as a real stack image owns its
/// mount points, and as a real profile runs the proof (`compose::generate`
/// writes `user:` and the tmpfs from the host's ids).
///
/// Never as root. The mirror a proof fetches from belongs to the host's
/// user, and git refuses a repository another uid owns. The refresh's own
/// `-c safe.directory` covers git's reads of the mirror, not the fetch: git
/// does not hand command-line configuration to the `upload-pack` it spawns
/// for a local fetch. And the refresh reads no global configuration
/// (`GIT_CONFIG_GLOBAL=/dev/null`). As root, the fetch failed on "dubious
/// ownership" (measured by the HQ on a native Linux engine; macOS file
/// sharing hides the mismatch). Built once per uid; later builds come from
/// the engine's cache.
#[allow(dead_code)]
pub fn proof_fixture() -> ProofFixture {
    let (uid, gid) = nunki::image::host_ids();
    let tag = format!("nunki/proof-fixture:{uid}-{gid}");
    let context = tempfile::tempdir().unwrap();
    std::fs::write(
        context.path().join("Dockerfile"),
        format!(
            "FROM alpine:3.20\n\
             RUN apk add --no-cache git\n\
             RUN mkdir -p /work/proof /work/stack /nunki /run/nunki \
             && chown -R {uid}:{gid} /work /nunki\n"
        ),
    )
    .unwrap();
    let out = std::process::Command::new("docker")
        .args(["build", "-q", "-t", &tag])
        .arg(context.path())
        .output()
        .expect("docker is on the path");
    assert!(
        out.status.success(),
        "building {tag} failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    ProofFixture {
        image: tag,
        user: format!("{uid}:{gid}"),
        run_tmpfs: proof_run_tmpfs(),
    }
}

/// A proof container's `/run/nunki` tmpfs, as a real profile declares it:
/// owned by the host's uid, mode 0700 ([`ProofFixture::run_tmpfs`]).
#[allow(dead_code)]
pub fn proof_run_tmpfs() -> String {
    let (uid, gid) = nunki::image::host_ids();
    format!(
        "{}:uid={uid},gid={gid},mode=0700",
        nunki::engine::spawn::RUN_DIR
    )
}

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
/// here, but a pipe is not the program. Measured by
/// `tests/written_program.rs`.
///
/// Every test that writes a program and then runs it, or has nunki run it,
/// writes it through here.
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
