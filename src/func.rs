use std::process::Command;

pub fn execute_command(cmd: &str) -> Result<(), std::io::Error> {
    #[cfg(not(target_os = "windows"))]
    Command::new("sh").arg("-c").arg(cmd).output()?;
    Ok(())
}
