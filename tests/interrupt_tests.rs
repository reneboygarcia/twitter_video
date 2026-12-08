#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const FAKE_YTDLP: &str = r#"#!/bin/sh
[ "$1" = "--version" ] && { echo 2099.01.01; exit 0; }
while [ $# -gt 0 ]; do [ "$1" = "-o" ] && out="$2"; shift; done
echo partial > "$out.part"
sleep 30
"#;

fn wait_until(timeout: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    condition()
}

fn is_empty_dir(dir: &Path) -> bool {
    fs::read_dir(dir).unwrap().next().is_none()
}

/// Starts twitdl in its own process group with a stalled fake `yt-dlp` first on PATH.
fn spawn_twitdl_with_stalled_ytdlp(shim_dir: &Path, output_dir: &Path) -> Child {
    let shim = shim_dir.join("yt-dlp");
    fs::write(&shim, FAKE_YTDLP).unwrap();
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();

    let path = format!("{}:{}", shim_dir.display(), std::env::var("PATH").unwrap());
    Command::new(env!("CARGO_BIN_EXE_twitdl"))
        .arg("https://x.com/user/status/1")
        .arg("-o")
        .arg(format!("{}/", output_dir.display()))
        .env("PATH", path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap()
}

#[test]
fn ctrl_c_removes_partial_download() {
    let work = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let shim_dir = work.path().join("bin");
    let output_dir = work.path().join("out");
    fs::create_dir_all(&shim_dir).unwrap();
    fs::create_dir_all(&output_dir).unwrap();

    let mut twitdl = spawn_twitdl_with_stalled_ytdlp(&shim_dir, &output_dir);
    assert!(
        wait_until(Duration::from_secs(15), || !is_empty_dir(&output_dir)),
        "fake yt-dlp never started writing"
    );

    // A terminal sends Ctrl+C to the whole foreground process group.
    let rc = unsafe { libc::killpg(twitdl.id() as i32, libc::SIGINT) };
    assert_eq!(rc, 0, "failed to signal the process group");
    assert!(
        wait_until(Duration::from_secs(10), || twitdl
            .try_wait()
            .unwrap()
            .is_some()),
        "twitdl did not exit after Ctrl+C"
    );

    let leftovers: Vec<_> = fs::read_dir(&output_dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert!(
        leftovers.is_empty(),
        "partial files left after Ctrl+C: {leftovers:?}"
    );
}
