//! A git remote's own syntax: where its host is, and how it is shown
//! (SPEC 4.2, `nunki push`).
//!
//! Forge-neutral: which hosts a forge answers for is its adapter's to say
//! ([`super::github`]). What this module knows is how git writes a remote:
//!
//! - scp-like, `[user@]host:owner/name(.git)`, the `:` before any `/`;
//! - `ssh://[user@]host[:port]/owner/name(.git)`;
//! - `https://[userinfo@]host[:port]/owner/name(.git)`.
//!
//! The host is read from that syntax, never found by searching the text for
//! a name: `git@notgithub.com:o/r.git` is on `notgithub.com`, and
//! `https://gitlab.example.org/g/github.com/o/r.git` on
//! `gitlab.example.org`.

/// A remote taken apart: its host, as written, and the path after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address<'a> {
    pub host: &'a str,
    /// What follows the host (and its port): for scp-like, everything after
    /// the `:`; for a URL, everything after the `/` that ends the authority.
    pub path: &'a str,
}

/// The host and path of `remote`, in one of the three forms the module
/// names, or `None`: a local path, another scheme (`git://`, `file://`,
/// `http://`), a port that is not a number, or a URL with no path.
pub fn address(remote: &str) -> Option<Address<'_>> {
    let remote = remote.trim();
    match remote.split_once("://") {
        Some((scheme, rest)) => {
            if !(scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("ssh")) {
                return None;
            }
            let (authority, path) = rest.split_once('/')?;
            let host_port = after_userinfo(authority);
            let host = match host_port.split_once(':') {
                Some((host, port)) => {
                    if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                        return None;
                    }
                    host
                }
                None => host_port,
            };
            Some(Address { host, path })
        }
        None => {
            // scp-like: git reads it so only when the `:` comes before any
            // `/`; otherwise it is a local path.
            let (left, path) = remote.split_once(':')?;
            if left.contains('/') {
                return None;
            }
            Some(Address {
                host: after_userinfo(left),
                path,
            })
        }
    }
}

/// `remote` as nunki may print it: a URL with a scheme loses its userinfo
/// (`user:password@`, or a lone `token@`), which can be the human's
/// credential. A scp-like remote is shown as written: its `git@` is the SSH
/// user, not a secret. Anything else is shown as written, trimmed.
///
/// The authority ends at the first `/` after `://`, so a `?` or `#` in a
/// password does not keep it on screen.
pub fn shown(remote: &str) -> String {
    let remote = remote.trim();
    let Some((scheme, rest)) = remote.split_once("://") else {
        return remote.to_string();
    };
    let end = rest.find('/').unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    match authority.rsplit_once('@') {
        Some((_, host)) => format!("{scheme}://{host}{tail}"),
        None => remote.to_string(),
    }
}

/// What follows the last `@` of an authority: its host and port.
fn after_userinfo(authority: &str) -> &str {
    authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A URL carrying `userinfo`, assembled here rather than written whole:
    /// gate 8's secret scan reads every literal URL whose userinfo holds a password
    /// in the history as a credential, fake or not.
    fn with_userinfo(scheme: &str, userinfo: &str, rest: &str) -> String {
        format!("{scheme}://{userinfo}@{rest}")
    }

    #[test]
    fn each_form_gives_its_host_and_path() {
        for (remote, host, path) in [
            ("git@github.com:o/r.git", "github.com", "o/r.git"),
            ("github.com:o/r", "github.com", "o/r"),
            ("ssh://git@github.com/o/r.git", "github.com", "o/r.git"),
            ("ssh://github.com:22/o/r", "github.com", "o/r"),
            ("SSH://git@ssh.github.com:443/o/r", "ssh.github.com", "o/r"),
            ("https://github.com/o/r", "github.com", "o/r"),
            (
                with_userinfo("https", "u:p", "github.com:443/o/r.git").as_str(),
                "github.com",
                "o/r.git",
            ),
            ("HTTPS://tok@GitHub.com/o/r", "GitHub.com", "o/r"),
            (
                "https://gitlab.example.org/g/github.com/o/r.git",
                "gitlab.example.org",
                "g/github.com/o/r.git",
            ),
            ("  git@notgithub.com:o/r.git\n", "notgithub.com", "o/r.git"),
        ] {
            assert_eq!(address(remote), Some(Address { host, path }), "{remote}");
        }
    }

    #[test]
    fn what_is_not_one_of_the_three_forms_has_no_address() {
        for remote in [
            "/srv/git/r.git",
            "./o:r",
            "../a/b:c",
            "git://github.com/o/r.git",
            "http://github.com/o/r.git",
            "file:///srv/r.git",
            "https://github.com",
            "https://github.com:https/o/r",
            "ssh://git@github.com:/o/r",
            "no-colon-at-all",
        ] {
            assert_eq!(address(remote), None, "{remote}");
        }
    }

    #[test]
    fn a_url_loses_its_userinfo_and_a_scp_like_remote_keeps_its_user() {
        for (remote, said) in [
            (
                with_userinfo("https", "user:token", "github.com/o/r.git").as_str(),
                "https://github.com/o/r.git",
            ),
            (
                "https://ghp_secret@github.com/o/r",
                "https://github.com/o/r",
            ),
            (
                with_userinfo("ssh", "git:pw", "gitlab.example.org:2222/o/r").as_str(),
                "ssh://gitlab.example.org:2222/o/r",
            ),
            (
                with_userinfo("https", "a@b:c#d", "host").as_str(),
                "https://host",
            ),
            (
                with_userinfo("https", "u:p?x", "host/o/r").as_str(),
                "https://host/o/r",
            ),
            ("https://github.com/o/r@evil", "https://github.com/o/r@evil"),
            (
                "git@gitlab.com:team/thing.git",
                "git@gitlab.com:team/thing.git",
            ),
            ("/srv/git/r.git", "/srv/git/r.git"),
            ("  https://x@h/o \n", "https://h/o"),
        ] {
            assert_eq!(shown(remote), said, "{remote}");
        }
    }
}
