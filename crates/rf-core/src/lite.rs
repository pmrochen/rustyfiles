//! rustyfiles lite's own names: everything that keeps lite apart from an installed rustyfiles on the same PC, in one place
//! (docs/lite/inventory.md, section 2). Code on the lite branch names these constants instead of a literal, so a sync with
//! upstream can see at a glance where lite differs, and `scripts/lite` can check that no new literal slipped in.
//!
//! What is NOT here is shared with rustyfiles on purpose: the settings and data folders (`%APPDATA%\rustyfiles`,
//! `%LOCALAPPDATA%\rustyfiles`), the settings file's lock, and the file of apps whose Open/Save windows stay Windows' own.

/// The name people see.
pub const NAME: &str = "rustyfiles lite";

/// The program's file (Cargo's `[[bin]]` of rf-app, Velopack's `-e`).
pub const EXE: &str = "rustyfiles-lite.exe";

/// Velopack's pack id: the install folder `%LOCALAPPDATA%\rustyfiles-lite`, and the start of [`APP_ID`].
pub const PACK_ID: &str = "rustyfiles-lite";

/// The app's id for the Start menu shortcut, the taskbar and notifications (Velopack sets `velopack.<pack id>`).
pub const APP_ID: &str = "velopack.rustyfiles-lite";

/// The portable copy's window id (upstream's `velopack.rustyfiles.portable`, discussion 1208).
pub const PORTABLE_APP_ID: &str = "velopack.rustyfiles-lite.portable";

/// The single-instance name (mutex and pipe), and the start of every other per-program name below.
pub const INSTANCE: &str = "rustyfiles-lite";

/// DirectLook's single-instance name: lite's DirectLook never answers the full app's Space, nor the other way round.
pub const DIRECTLOOK_INSTANCE: &str = "directlook-lite";

/// The Run value that starts DirectLook with Windows (upstream: "DirectLook").
pub const DIRECTLOOK_RUN_VALUE: &str = "DirectLook lite";

/// The Open/Save dialog DLL (rf-dialog's `[lib] name`). A name of its own makes the full app see lite's registration as not
/// its own, so neither program takes the dialogs back from the other at start (inventory, section 2).
pub const DIALOG_DLL: &str = "rustyfiles_lite_dialog.dll";

/// Where lite's releases are published and its updates come from.
pub const REPO: &str = "https://github.com/pmrochen/rustyfiles";

/// The project lite is made from, named on the About page.
pub const UPSTREAM: &str = "https://github.com/gelenmedya/rustyfiles";

/// Whether `file_name` (a program's file name, any case) is lite's program.
pub fn is_exe(file_name: &str) -> bool {
    file_name.eq_ignore_ascii_case(EXE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_fit_together() {
        assert_eq!(APP_ID, format!("velopack.{PACK_ID}"));
        assert!(PORTABLE_APP_ID.starts_with(APP_ID));
        assert_eq!(EXE, format!("{INSTANCE}.exe"));
        assert!(DIALOG_DLL.ends_with(".dll") && !DIALOG_DLL.contains('-'), "a cdylib's name has no hyphen");
        assert!(is_exe("RUSTYFILES-LITE.EXE") && !is_exe("rustyfiles.exe"));
    }
}
