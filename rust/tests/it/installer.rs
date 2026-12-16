//! `install.sh` and `install.ps1` from clone to linked skill, with a local repository and a local release server.
use crate::{
    common::*,
    install::{machine, program, Machine},
    install_hooks::sh,
    server::Server,
};
use sha2::{Digest, Sha256};
use std::{path::PathBuf, process::Command};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const EXE: &str = std::env::consts::EXE_SUFFIX;
const DEST: &str = "home/.agents/skills/delivering-tickets";

#[derive(Clone, Copy)]
enum Script {
    Bash,
    /// The program: Windows PowerShell or PowerShell 7.
    PowerShell(&'static str),
}
fn scripts() -> Vec<Script> {
    let mut all = vec![Script::Bash];
    if cfg!(windows) {
        all.push(Script::PowerShell("powershell"));
        if Command::new("pwsh").arg("-Version").output().is_ok() {
            all.push(Script::PowerShell("pwsh"));
        }
    }
    all
}
fn asset() -> String {
    let arm = std::env::var("PROCESSOR_IDENTIFIER").is_ok_and(|v| v.starts_with("ARM"));
    let cpu = if arm || cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    format!("dt-{}-{cpu}{EXE}", std::env::consts::OS)
}
fn dt() -> Vec<u8> {
    std::fs::read(env!("CARGO_BIN_EXE_dt")).unwrap()
}

/// The skill as a repository to clone, a release server, and a PATH without agents or cargo of the host.
struct Release {
    m: Machine,
    server: Server,
    script: Script,
}
fn release(script: Script) -> Release {
    let m = machine(&["claude"]);
    m.0.write(
        "skill/SKILL.md",
        format!("---\nname: delivering-tickets\nversion: {VERSION}\n---\n"),
    );
    m.0.write("skill/rust/Cargo.toml", "");
    let r = Release {
        m,
        server: Server::start(),
        script,
    };
    r.git(&["init", "-q", "-b", "main"]);
    r.commit();
    r
}
impl Release {
    fn git(&self, args: &[&str]) {
        self.m.0.git(&[&["-C", "skill"], args].concat());
    }
    fn commit(&self) {
        self.git(&["add", "-A"]);
        let user = ["-c", "user.name=T", "-c", "user.email=t@example.com"];
        let commit = ["-c", "commit.gpgsign=false", "commit", "-q", "-m", "x"];
        self.git(&[&user[..], &commit].concat());
    }
    fn publish(&self, binary: &[u8], listed: &[u8]) {
        let sum = format!("{:x}", Sha256::digest(listed));
        let sums = format!("{}  dt-other-x64\n{sum}  {}\n", "0".repeat(64), asset());
        self.server
            .route(&format!("/v{VERSION}/SHA256SUMS"), 200, sums);
        self.server
            .route(&format!("/v{VERSION}/{}", asset()), 200, binary);
    }
    fn run(&self, project: Option<&str>, dry_run: bool) -> Run {
        let hidden = |dir: &PathBuf| {
            ["cargo", "claude", "codex", "copilot"].iter().any(|name| {
                ["", ".exe", ".cmd"]
                    .iter()
                    .any(|ext| dir.join(format!("{name}{ext}")).is_file())
            })
        };
        let host = std::env::var_os("PATH").unwrap();
        let path = std::env::join_paths(
            [self.m.0.path("bin")]
                .into_iter()
                .chain(std::env::split_paths(&host).filter(|d| !hidden(d))),
        )
        .unwrap();
        let mut c = match self.script {
            Script::Bash => {
                let mut c = Command::new(sh().with_file_name(format!("bash{EXE}")));
                c.arg(skill().join("install.sh"));
                if let Some(dir) = project {
                    c.args(["--project", "--dir", dir]);
                }
                if dry_run {
                    c.arg("--dry-run");
                }
                c
            }
            Script::PowerShell(program) => {
                let mut line = format!(
                    "[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false); & '{}'",
                    skill().join("install.ps1").display()
                );
                if let Some(dir) = project {
                    line += &format!(" -Project -Dir '{dir}'");
                }
                if dry_run {
                    line += " -DryRun";
                }
                let mut c = Command::new(program);
                c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command"])
                    .arg(line);
                c
            }
        };
        c.env("PATH", path);
        let (repo, companions, base) = (
            posix(&self.m.0.path("skill")),
            posix(&self.m.0.path("collection")),
            self.server.url(),
        );
        self.m.0.command(
            c,
            &[
                ("DT_REPO", &repo),
                ("DT_COMPANIONS_REPO", &companions),
                ("DT_RELEASE_BASE", &base),
                ("FAKE_BUILD", env!("CARGO_BIN_EXE_dt")),
            ],
            "",
        )
    }
    fn installed(&self, dest: &str) -> Vec<u8> {
        std::fs::read(self.m.0.path(&format!("{dest}/bin/dt{EXE}"))).unwrap_or_default()
    }
}

#[test]
fn a_release_is_downloaded_verified_and_kept_until_it_changes() {
    for script in scripts() {
        let r = release(script);
        r.publish(&dt(), &dt());
        r.run(None, true)
            .code(0)
            .has("CLONE ")
            .has(&format!("DOWNLOAD {} {VERSION}", asset()))
            .has("DRY RUN (global)");
        assert!(!r.m.0.exists("home/.claude"));
        assert!(r.installed(DEST) == dt());

        let sums = r.m.0.read(&format!("{DEST}/bin/SHA256SUMS"));
        assert!(sums.contains(&asset()));
        r.m.0
            .write("skill/reference/new.md", "added after the first install");
        r.commit();
        r.run(None, false)
            .code(0)
            .has("UPDATE ")
            .has(&format!("DT {VERSION} is up to date"))
            .has("DONE (global)");
        assert!(r.m.0.exists(&format!("{DEST}/reference/new.md")));
        assert!(r
            .m
            .linked_to("home/.claude/skills/delivering-tickets", DEST));
        assert!(r.m.0.exists("home/.claude/skills/alpha"));

        r.m.0.write(&format!("{DEST}/bin/dt{EXE}"), "damaged");
        r.run(None, false).code(0).has("DOWNLOAD ");
        assert!(r.installed(DEST) == dt());
        let left = std::fs::read_dir(r.m.0.path(&format!("{DEST}/bin"))).unwrap();
        assert_eq!(left.count(), 2, "temporary files stayed behind");
    }
}

#[test]
fn a_bad_download_is_never_installed() {
    for script in scripts() {
        let r = release(script);
        program(&r.m.0, "cargo", "exit 0");
        r.publish(b"something else", &dt());
        r.run(None, false)
            .code(1)
            .has("does not match the checksum")
            .lacks("BUILD");
        assert!(r.installed(DEST).is_empty());
        assert!(!r.m.0.exists("home/.claude"));
        r.server
            .route(&format!("/v{VERSION}/SHA256SUMS"), 200, "nothing\n");
        r.run(None, false)
            .code(1)
            .has(&format!("has no {}", asset()));
        assert!(!r.m.0.exists(&format!("{DEST}/bin/SHA256SUMS")));
    }
}

#[test]
fn without_a_release_dt_is_built_or_the_install_stops() {
    for script in scripts() {
        let r = release(script);
        r.run(None, false).code(1).has("no Rust toolchain");
        assert!(!r.m.0.exists("home/.claude"));

        match script {
            Script::Bash => {
                let body = format!("#!/bin/sh\nfor last; do :; done\nmkdir -p \"$last/release\"\ncp \"$FAKE_BUILD\" \"$last/release/dt{EXE}\"\n");
                r.m.0.write("bin/cargo", body);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mode = std::fs::Permissions::from_mode(0o755);
                    std::fs::set_permissions(r.m.0.path("bin/cargo"), mode).unwrap();
                }
            }
            Script::PowerShell(_) => r.m.0.write(
                "bin/cargo.ps1",
                "$d = Join-Path $args[-1] 'release'; mkdir -Force $d | Out-Null; Copy-Item $env:FAKE_BUILD (Join-Path $d 'dt.exe'); exit 0\n",
            ),
        }
        r.m.0
            .write(&format!("{DEST}/bin/SHA256SUMS"), "of an older release\n");
        r.run(None, false).code(0).has("BUILD dt ").has("DONE");
        assert!(r.installed(DEST) == dt());
        assert!(!r.m.0.exists(&format!("{DEST}/bin/SHA256SUMS")));
    }
}

#[test]
fn a_project_install_and_a_folder_in_the_way() {
    for script in scripts() {
        let r = release(script);
        r.publish(&dt(), &dt());
        r.m.0.git(&["init", "-q", "app"]);
        r.run(Some("app"), false)
            .code(0)
            .has("SCOPE project ")
            .has("DONE (project)");
        let dest = "app/.agents/skills/delivering-tickets";
        assert!(r.m.linked_to("app/.claude/skills/delivering-tickets", dest));
        assert!(!r.m.0.exists("home/.agents") && !r.m.0.exists("home/.claude"));

        r.run(Some("gone"), false)
            .code(1)
            .has("project folder not found");
        r.m.0.write(&format!("{DEST}/mine.txt"), "mine");
        r.run(None, false).code(1).has("is not a git clone");
        assert_eq!(r.m.0.read(&format!("{DEST}/mine.txt")), "mine");
    }
}
