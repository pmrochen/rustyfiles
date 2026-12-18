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
