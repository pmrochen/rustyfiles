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

/// The launcher at the root of the install folder and of the portable zip (lite's rustyfiles-launcher in place of Velopack's stub).
/// Velopack names it after the pack title, which is also the name of the shortcuts, the taskbar's and Task Manager's entry, and
/// Apps; so it is the name people see, with its space ("rustyfiles lite", Paweł 2026-12-19).
pub const LAUNCHER: &str = "rustyfiles lite.exe";

/// The shortcuts the installer makes (Start menu, desktop), and the taskbar pin made from them: Velopack names them after the
/// pack title too.
pub const SHORTCUT: &str = "rustyfiles lite.lnk";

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

/// Lite's names on Linux (docs/lite/inventory.md, section 9): the packages install the program into the system's own folders,
/// beside the full rustyfiles', so every name differs from it.
pub mod linux {
    /// The program in `/usr/bin` (Cargo's `[[bin]]` of rf-app), and the packages' name. The packages put it and DirectLook in
    /// `/usr/lib/rustyfiles-lite/` (DirectLook is found beside the program, and `/usr/bin/directlook` is the full app's), with a
    /// link in `/usr/bin`.
    pub const PROGRAM: &str = "rustyfiles-lite";
    /// The window's app id (Wayland) and class (X11), which the desktop entry names to group the windows under its icon.
    pub const APP_ID: &str = "com.rustyfiles.lite.linux";
    /// The desktop entry, `<APP_ID>.desktop`: it is also the name mimeapps.list gives the default file manager.
    pub const DESKTOP_ID: &str = "com.rustyfiles.lite.linux.desktop";
    /// The icon's name in the icon theme.
    pub const ICON: &str = "rustyfiles-lite";

    /// The full rustyfiles' names on Linux.
    pub mod full {
        pub const DESKTOP_ID: &str = "com.rustyfiles.linux.desktop";
    }

    /// Who holds the default file manager role, from the desktop entry mimeapps.list names for `inode/directory` (`None` or empty:
    /// nobody set one).
    pub fn default_fm_holder(desktop_id: Option<&str>) -> super::Holder {
        match desktop_id.map(str::trim) {
            None | Some("") => super::Holder::Nobody,
            Some(DESKTOP_ID) => super::Holder::Lite,
            Some(full::DESKTOP_ID) => super::Holder::Full,
            Some(_) => super::Holder::Other,
        }
    }
}

/// The full rustyfiles' own names, for the roles that one program holds at a time (inventory, section 2 and rule 11).
pub mod full {
    /// Its program file.
    pub const EXE: &str = "rustyfiles.exe";
    /// Its Open/Save dialog DLL.
    pub const DIALOG_DLL: &str = "rustyfiles_dialog.dll";
    /// Its DirectLook's single-instance name.
    pub const DIRECTLOOK_INSTANCE: &str = "directlook";
}

/// Which program holds a role that only one program can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    Lite,
    /// The full rustyfiles, installed beside lite.
    Full,
    /// A program that is neither.
    Other,
    /// Nobody: Windows' own.
    Nobody,
}

/// The file name at the end of a Windows path (also on another system, for the tests).
fn file_of(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// Who holds the Open/Save dialogs, from the DLL paths Windows' two dialog classes are registered with. One class registered
/// apart from the other (a half-done switch) counts for the first.
pub fn dialogs_holder(paths: &[String]) -> Holder {
    let Some(path) = paths.first() else { return Holder::Nobody };
    let file = file_of(path);
    if file.eq_ignore_ascii_case(DIALOG_DLL) {
        Holder::Lite
    } else if file.eq_ignore_ascii_case(full::DIALOG_DLL) {
        Holder::Full
    } else {
        Holder::Other
    }
}

/// Who holds the default file manager role, from the program Windows' folder verb starts (`None`: Explorer).
pub fn default_fm_holder(exe: Option<&str>) -> Holder {
    let Some(exe) = exe else { return Holder::Nobody };
    let file = file_of(exe);
    if is_exe(file) {
        Holder::Lite
    } else if file.eq_ignore_ascii_case(full::EXE) {
        Holder::Full
    } else {
        Holder::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_fit_together() {
        assert_eq!(APP_ID, format!("velopack.{PACK_ID}"));
        assert!(PORTABLE_APP_ID.starts_with(APP_ID));
        assert_eq!(EXE, format!("{INSTANCE}.exe"));
        assert_eq!(LAUNCHER, format!("{NAME}.exe"));
        assert_eq!(SHORTCUT, format!("{NAME}.lnk"));
        assert!(DIALOG_DLL.ends_with(".dll") && !DIALOG_DLL.contains('-'), "a cdylib's name has no hyphen");
        assert!(is_exe("RUSTYFILES-LITE.EXE") && !is_exe("rustyfiles.exe"));
    }

    #[test]
    fn the_linux_names_fit_together() {
        assert_eq!(linux::DESKTOP_ID, format!("{}.desktop", linux::APP_ID));
        assert_eq!(linux::PROGRAM, INSTANCE);
        assert_eq!(linux::default_fm_holder(Some("com.rustyfiles.lite.linux.desktop")), Holder::Lite);
        assert_eq!(linux::default_fm_holder(Some("com.rustyfiles.linux.desktop\n")), Holder::Full);
        assert_eq!(linux::default_fm_holder(Some("thunar.desktop")), Holder::Other);
        assert_eq!(linux::default_fm_holder(Some("")), Holder::Nobody);
        assert_eq!(linux::default_fm_holder(None), Holder::Nobody);
    }

    #[test]
    fn the_holder_of_a_role_is_told_by_its_file_name() {
        let paths = |p: &str| vec![p.to_string(), p.to_string()];
        assert_eq!(dialogs_holder(&[]), Holder::Nobody);
        assert_eq!(dialogs_holder(&paths(r"C:\Users\a\AppData\Local\rustyfiles-lite\dialog\1.3.0-1-2\rustyfiles_lite_dialog.dll")), Holder::Lite);
        assert_eq!(dialogs_holder(&paths(r"C:\Users\a\AppData\Local\rustyfiles\dialog\1.3.0-1-2\RUSTYFILES_DIALOG.DLL")), Holder::Full);
        assert_eq!(dialogs_holder(&paths(r"C:\Program Files\Other\dialog.dll")), Holder::Other);
        // (a name that only ends like the full app's is not the full app's)
        assert_eq!(dialogs_holder(&paths(r"C:\x\not_rustyfiles_dialog.dll")), Holder::Other);
        assert_eq!(default_fm_holder(None), Holder::Nobody);
        assert_eq!(default_fm_holder(Some(r"C:\x\current\rustyfiles-lite.exe")), Holder::Lite);
        assert_eq!(default_fm_holder(Some(r"C:\x\current\rustyfiles.exe")), Holder::Full);
        assert_eq!(default_fm_holder(Some(r"C:\x\myrustyfiles.exe")), Holder::Other);
    }
}
