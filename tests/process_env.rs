use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cellar::commands::kill::kill_prefix_processes;
use cellar::commands::ps::build_ps_command;
use cellar::process::find_processes_with_env_content;

fn unique_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time works")
        .as_nanos();
    format!("CELLAR_PROCFS_TEST_{nanos}")
}

#[test]
fn finds_process_with_env_content() {
    let token = unique_token();
    let mut child = Command::new("sleep")
        .arg("5")
        .env(&token, "present")
        .spawn()
        .expect("spawn sleep");

    let pid = child.id() as i32;

    let found = (0..20).find_map(|_| {
        let matches = find_processes_with_env_content(&token).expect("scan processes");
        if matches.contains(&pid) {
            Some(matches)
        } else {
            thread::sleep(Duration::from_millis(50));
            None
        }
    });

    let matches = found.expect("should find spawned process");
    assert!(matches.contains(&pid));
    let command = build_ps_command(Path::new(&token), &[]).expect("build ps command");
    let args: Vec<_> = command
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert!(args.windows(2).any(|pair| pair == ["-p", &pid.to_string()]));
    child.kill().ok();
    let _ = child.wait();
}

#[test]
fn kills_processes_matching_prefix_with_sigterm_by_default() {
    let token = unique_token();
    let mut child = Command::new("sleep")
        .arg("5")
        .env(&token, "present")
        .spawn()
        .expect("spawn sleep");
    let pid = child.id() as i32;

    let matches = kill_prefix_processes(Path::new(&token), false).expect("send SIGTERM");

    assert!(matches.contains(&pid));
    let status = child.wait().expect("wait for child");
    assert_eq!(status.signal(), Some(15));
}

#[test]
fn kills_processes_matching_prefix_with_sigkill_when_forced() {
    let token = unique_token();
    let mut child = Command::new("sleep")
        .arg("5")
        .env(&token, "present")
        .spawn()
        .expect("spawn sleep");
    let pid = child.id() as i32;

    let matches = kill_prefix_processes(Path::new(&token), true).expect("send SIGKILL");

    assert!(matches.contains(&pid));
    let status = child.wait().expect("wait for child");
    assert_eq!(status.signal(), Some(9));
}

#[test]
fn builds_system_ps_with_prefix_pids_and_forwarded_args() {
    let command =
        build_ps_command(Path::new("/tmp/game-prefix"), &["-f".into()]).expect("build ps command");
    let args: Vec<_> = command
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args[0], "-f");
    assert_eq!(args[1], "-o");
    assert_eq!(args[2], "pid,ppid,stat,etime,cmd");
    assert_eq!(args[3], "-p");
}
