//! lite: what rustyfiles lite asks of Windows about the full rustyfiles installed beside it (docs/lite/inventory.md, section 2).

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
use windows::core::PCWSTR;

/// Whether a program with the single-instance name `app` runs now in this session (its mutex is there). For the full app's
/// DirectLook (`rf_core::lite::full::DIRECTLOOK_INSTANCE`), whose name lite's own never uses.
pub fn app_runs(app: &str) -> bool {
    let name: Vec<u16> = crate::single_instance::names_for(app).0.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        match OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, PCWSTR(name.as_ptr())) {
            Ok(h) => {
                let _ = CloseHandle(h);
                true
            }
            Err(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    /// The files the launcher compiles in as well (dialog_reg.rs, default_fm_undo.rs) cannot name rf-core, so they write lite's
    /// names as literals: they must be lite's.
    #[test]
    fn the_launchers_shared_files_use_lites_names() {
        assert_eq!(crate::dialog_reg::DLL_NAME, rf_core::lite::DIALOG_DLL);
        assert_eq!(crate::default_fm_undo::APP_NAME, rf_core::lite::INSTANCE);
        assert_eq!(crate::default_fm_undo::PROGID, format!("{}.Archive", rf_core::lite::INSTANCE));
    }
}
