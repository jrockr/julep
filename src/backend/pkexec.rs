use std::process::Command;

/// Run a command through pkexec (polkit prompts) and capture its output.
///
/// The command is executed by the Julep binary itself (`julep __run ...`),
/// so the polkit prompt shows Julep's own action instead of a generic exec.
pub fn run(argv: &[&str]) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|err| format!("current exe: {err}"))?;
    let output = Command::new("pkexec")
        .arg(&exe)
        .arg("__run")
        .args(argv)
        .output()
        .map_err(|err| format!("could not start pkexec: {err}"))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    if output.status.success() {
        Ok(text.trim().to_string())
    } else {
        Err(format!("exit {:?}: {}", output.status.code(), text.trim()))
    }
}
