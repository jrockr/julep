use std::process::Command;

/// Run a command through pkexec (polkit prompts) and capture its output.
pub fn run(argv: &[&str]) -> Result<String, String> {
    let Some((program, args)) = argv.split_first() else {
        return Err("empty command".into());
    };
    let output = Command::new("pkexec")
        .arg(program)
        .args(args)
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
