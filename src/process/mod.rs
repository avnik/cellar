use anyhow::Result;

pub fn find_processes_with_env_content(needle: &str) -> Result<Vec<i32>> {
    let mut matches = Vec::new();

    for proc_result in procfs::process::all_processes()? {
        let Ok(proc) = proc_result else {
            continue;
        };

        let Ok(env) = proc.environ() else {
            continue;
        };

        if env.into_iter().any(|(key, value)| {
            format!("{}={}", key.to_string_lossy(), value.to_string_lossy()).contains(needle)
        }) {
            matches.push(proc.pid());
        }
    }

    Ok(matches)
}
