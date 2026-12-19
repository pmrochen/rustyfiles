//! lite: what rustyfiles lite asks of Linux about the full rustyfiles installed beside it (docs/lite/inventory.md, section 9), the
//! counterpart of rf-win's `lite.rs`.

/// Whether a program with the single-instance name `app` runs now. Only asked for the full app's DirectLook, which on Windows answers
/// Space in Explorer; on Linux no DirectLook reaches into another program, so the two never meet.
pub fn app_runs(_app: &str) -> bool {
    false
}

/// The desktop entry mimeapps.list names as the folder handler (`xdg-mime query default inode/directory`), `None` when it cannot be
/// asked. Run off the interface thread: it starts a program.
pub fn default_fm_desktop_id() -> Option<String> {
    let out = std::process::Command::new("xdg-mime").args(["query", "default", "inode/directory"]).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}
