use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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

    child.kill().ok();
    let _ = child.wait();

    let matches = found.expect("should find spawned process");
    assert!(matches.contains(&pid));
}
