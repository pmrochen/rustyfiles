//! lite: what rustyfiles lite leaves out, in one place (docs/lite/inventory.md, sections 3 and 4).
//!
//! A hidden feature is switched off where it starts and where it is shown: its Settings page, its rows, its menu entries, its start-up
//! work and its command-line arguments. Its code is still built, and its settings are never changed: the settings file is shared with
//! the full app, and a value lite set to "off" would be written back and switch the feature off there too (`settings_merge.rs` writes
//! what a process changed). So a hidden feature's setting may well be on; lite just never acts on it.
//!
//! Test builds see the full app (`has` is true there): upstream's tests look at the features lite hides, and every new one would
//! fail on lite. Lite's own rules are pure functions below with their own tests.

use crate::settings_nav::{Place, Sub};

/// A feature lite leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    /// The Dock: Start, apps, tray, control centre, notifications, calendar, weather.
    Dock,
    /// rustyfiles' own desktop.
    Desktop,
    /// rustyfiles as the Windows shell, and its guard.
    Shell,
    /// The Alt+Tab window switcher.
    Switcher,
    /// The screen snip and its text recognition.
    Snip,
    /// The taskbar preview (`--bar-preview`).
    TaskbarPreview,
    /// The HyperGlass material.
    HyperGlass,
    /// The pointer's motion blur and shake to find.
    HyperMouse,
    /// The New Year decorations.
    Seasonal,
    /// Sending files to other PCs.
    Ferry,
    /// HyperDownload and its Downloads page.
    HyperDownload,
    /// The add-ons store, with the themes market on its page (choosing a theme already there stays).
    Addons,
    /// The speed test (since 1.3.5 a part of Settings › Diagnostics).
    SpeedTest,
    /// "Buy me a coffee" and "star on GitHub" prompts (About credits rustyfiles instead). This is the prompts that come up on
    /// their own (the strip, the notices); About's "Buy a coffee for the developer" row stays in lite, as part of the credit to
    /// rustyfiles' developer (decided 2026-12-19). Do not hide that row, and do not tie it to this feature.
    Donate,
    /// The quick search window over other programs and its global shortcut (searching inside the window stays).
    HyperSearch,
    /// The folder organizer's rules.
    Organizer,
    /// The administrator helper (a scheduled task).
    AdminHelper,
    /// The global shortcut that stops a USB drive.
    UsbHotkey,
    /// The "What's new" tab after an update: it shows off the full app's new features, most of which lite leaves out, and links to
    /// their Settings pages (1.3.3: desktop snow, the Dock, the desktop's selection).
    WhatsNew,
    /// rustyfiles' own emoji panel on Win+. (1.3.4): it takes a Windows shortcut over, through the Dock's keyboard layer.
    EmojiPanel,
    /// HyperDrive (1.3.4): cloud accounts through the add-on's own rclone, mounted as drive letters.
    HyperDrive,
    /// The Nightly update channel (1.3.5): the full app's daily builds, from a repository of their own. Lite has no nightly builds,
    /// and an update from there would be the full app's.
    Nightly,
    /// "rustyfiles on the taskbar" (1.3.5): asks Windows to pin the program to the taskbar, beside File Explorer's icon. It is about
    /// lite's own icon and Windows asks first (rule 9), but it changes the taskbar (rule 2); kept (see `KEPT`).
    TaskbarPin,
}

/// The features lite has after all (none yet: a feature moves here when you say "keep this one").
const KEPT: &[Feature] = &[
    // (Paweł, 2026-12-29: "Enable taskbar pinning for the next release")
    Feature::TaskbarPin,
];

/// Whether lite has `feature`. Always in test builds (see the module).
pub fn has(feature: Feature) -> bool {
    cfg!(test) || KEPT.contains(&feature)
}

/// The feature a Settings sub-page belongs to, when it belongs to one that lite may hide.
fn feature_of(sub: Sub) -> Option<Feature> {
    Some(match sub {
        Sub::GeneralSeasonal => Feature::Seasonal,
        Sub::HyperMouse => Feature::HyperMouse,
        Sub::HyperSearch => Feature::HyperSearch,
        Sub::DockGeneral | Sub::DockLook | Sub::DockLeft | Sub::DockMiddle | Sub::DockRight => Feature::Dock,
        Sub::DockAltTab => Feature::Switcher,
        Sub::Desktop => Feature::Desktop,
        Sub::Addons => Feature::Addons,
        // (the add-ons' own pages, 1.3.5: each installs another program, rule 4)
        Sub::AddonHyperTask | Sub::AddonInalterm => Feature::Addons,
        Sub::AddonHyperDownload => Feature::HyperDownload,
        Sub::AddonHypersnip => Feature::Snip,
        Sub::AddonHyperdrive => Feature::HyperDrive,
        Sub::Ferry => Feature::Ferry,
        Sub::Organizer => Feature::Organizer,
        Sub::Admin => Feature::AdminHelper,
        _ => return None,
    })
}

/// Whether Settings lists the sub-page `sub`.
pub fn shows_sub(sub: Sub) -> bool {
    feature_of(sub).is_none_or(has)
}

/// Whether the Settings Overview shows the chip of the feature whose hero switch is `id` (`settings_overview::FEATURES`): only
/// DirectLook's and those of features lite has. An unknown one is hidden: a new chip is a new feature, sorted at the next sync.
pub fn shows_feature_chip(id: &str) -> bool {
    shows_feature_chip_with(id, has)
}

fn shows_feature_chip_with(id: &str, has: impl Fn(Feature) -> bool) -> bool {
    match id {
        "directlook_enabled" => true,
        "dock_enabled" | "dock_hyperisland" => has(Feature::Dock),
        "shell_desktop_cover" => has(Feature::Desktop),
        "quick_search" => has(Feature::HyperSearch),
        "cursor_blur" => has(Feature::HyperMouse),
        "ferry_enabled" => has(Feature::Ferry),
        "org:auto_enabled" => has(Feature::Organizer),
        _ => false,
    }
}

/// Whether the toolbar has the button `key` (`toolbar_layout`'s names): not Ferry's when Ferry is hidden, even if the full app
/// switched it on in the shared settings. Settings does not list it either.
pub fn shows_toolbar_button(key: &str) -> bool {
    shows_toolbar_button_with(key, has)
}

fn shows_toolbar_button_with(key: &str, has: impl Fn(Feature) -> bool) -> bool {
    match key {
        "ferry" => has(Feature::Ferry),
        _ => true,
    }
}

/// `place`, or where Settings opens instead when it is a hidden sub-page (an old `--settings=dock`, a button of a hidden feature):
/// the first page of General.
pub fn visible_place(place: Place) -> Place {
    match place.sub {
        Some(sub) if !shows_sub(sub) => Place::sub(Sub::GeneralLanguage),
        _ => place,
    }
}

/// Whether the first command-line word starts a part of a hidden feature: the process then ends without doing anything. (The full
/// app's own Dock, shell and helpers start the full app's program, never this one; these come from a shortcut or a script.)
pub fn refuses_arg(first: Option<&str>) -> bool {
    refuses_arg_with(first, has)
}

fn refuses_arg_with(first: Option<&str>, has: impl Fn(Feature) -> bool) -> bool {
    let Some(arg) = first else { return false };
    let feature = match arg {
        a if crate::shell::is_host_arg(Some(a)) || a == crate::search_pipe::START_ARG || a == rf_win::inputlang::SETTINGS_ARG => Feature::Dock,
        a if a == crate::shell::probe::ARG || a == "--shell-restart" => Feature::Shell,
        a if a == crate::shell::desktop::args::ARG || a == rf_win::desktop::shared_delete::ARG => Feature::Desktop,
        a if a == crate::shell::switcher::ARG => Feature::Switcher,
        "--bar-preview" => Feature::TaskbarPreview,
        // (the Dock's HyperIsland selecting a file on a cold start, 1.3.4; dock::hyperisland::open::SELECT_ARG is Windows only)
        "--island-select" => Feature::Dock,
        // (the Dock's hold on Explorer's taskbar auto-hide, given back after a killed Dock, 1.3.5)
        a if a == rf_win::taskbar_autohide::RELEASE_ARG => Feature::Dock,
        a if crate::snip::is_arg(Some(a)) => Feature::Snip,
        a if crate::cursor_blur::is_arg(Some(a)) => Feature::HyperMouse,
        a if a == crate::quick_search::LAUNCH_ARG => Feature::HyperSearch,
        a if a == crate::downloads_view::LAUNCH_ARG || a.starts_with("--hd-follow=") => Feature::HyperDownload,
        _ => return false,
    };
    !has(feature)
}

/// Whether this program holds the default file manager role (Windows' folder verb names lite's own program). The role's other part,
/// catching Explorer's folder windows, follows it: with both apps installed and the switch on in the shared settings, only the one
/// that holds the role closes an Explorer window and opens the folder (docs/lite/inventory.md, rule 11).
pub fn holds_default_fm() -> bool {
    // (Linux: as last read by `holders`, since asking means starting xdg-mime and this is asked on the interface thread; Linux has no
    // Explorer windows to catch, so nothing waits on the answer there)
    if cfg!(not(windows)) {
        return holders().1 == rf_core::lite::Holder::Lite;
    }
    fm_holder_now() == rf_core::lite::Holder::Lite
}

/// Who holds the default file manager role now: the program Windows' folder verb starts, or on Linux the desktop entry mimeapps.list
/// names for folders. It asks the system, so it is not for the interface thread.
fn fm_holder_now() -> rf_core::lite::Holder {
    #[cfg(windows)]
    {
        let exe = rf_win::default_fm::registered_exe(rf_win::default_fm::CLASSES);
        rf_core::lite::default_fm_holder(exe.as_ref().map(|e| e.to_string_lossy()).as_deref())
    }
    #[cfg(not(windows))]
    {
        rf_core::lite::linux::default_fm_holder(rf_win::lite::default_fm_desktop_id().as_deref())
    }
}

/// Who holds the Open/Save dialogs, and who holds the default file manager role, as last read (see [`holders`]).
static HOLDERS: std::sync::Mutex<Option<(rf_core::lite::Holder, rf_core::lite::Holder)>> = std::sync::Mutex::new(None);
static HOLDERS_READ_MS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(i64::MIN);

/// Who holds the Open/Save dialogs and who the default file manager role (`Nobody` until first read), for Settings to say so
/// (docs/lite/inventory.md, rule 11). Read from the registry on a thread of its own, at most every two seconds while it is asked
/// for: Settings draws on the interface thread, which never waits on the registry.
pub fn holders() -> (rf_core::lite::Holder, rf_core::lite::Holder) {
    use std::sync::atomic::Ordering::Relaxed;
    let now = chrono::Utc::now().timestamp_millis();
    let last = HOLDERS_READ_MS.load(Relaxed);
    if now.saturating_sub(last) > 2000 && HOLDERS_READ_MS.compare_exchange(last, now, Relaxed, Relaxed).is_ok() {
        std::thread::spawn(|| {
            let dialogs = rf_core::lite::dialogs_holder(&rf_win::dialog_reg::registered_paths(rf_win::dialog_reg::CLASSES));
            let fm = fm_holder_now();
            *HOLDERS.lock().unwrap_or_else(|e| e.into_inner()) = Some((dialogs, fm));
        });
    }
    HOLDERS.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or((rf_core::lite::Holder::Nobody, rf_core::lite::Holder::Nobody))
}

/// Whether the full rustyfiles' DirectLook runs: it answers Space in Explorer then, and lite's DirectLook stays out of the way, so
/// one press never opens two previews (rule 11; as DirectLook already does for QuickLook). Neither hook takes the key from the
/// other, so lite's answers again as soon as the full one is gone.
pub fn full_directlook_runs() -> bool {
    !cfg!(test) && rf_win::lite::app_runs(rf_core::lite::full::DIRECTLOOK_INSTANCE)
}

/// The Settings rows of hidden features on pages lite keeps, by their titles (Turkish source texts, as `t!` takes them). A test
/// checks that each still exists upstream: a renamed row would show again unseen.
const HIDDEN_ROWS: &[(&str, Feature)] = &[
    ("Windows kabuğu olarak rustyfiles (deneysel)", Feature::Shell),
    ("Aç / Kaydet penceresinde de HyperGlass", Feature::HyperGlass),
    ("Win+. ile rustyfiles emoji panelini aç", Feature::EmojiPanel),
];

/// Whether the Settings row titled `title` (as shown, in the interface's language) belongs to a hidden feature.
pub fn hides_row(title: &str) -> bool {
    HIDDEN_ROWS.iter().any(|(key, feature)| !has(*feature) && crate::i18n::t(key) == title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_of_hidden_parts_are_refused_and_folders_are_not() {
        let none = |_: Feature| false;
        for arg in ["--dock", "--shell", "--no-window", "--shell-probe", "--shell-restart", "--desktop-preview", "--switcher-preview", "--bar-preview", "--snip", "--cursor-blur", "--quick-search", "--downloads", "--hd-follow=12", "--release-taskbar-autohide"] {
            assert!(refuses_arg_with(Some(arg), none), "{arg}");
            assert!(!refuses_arg_with(Some(arg), |_| true), "{arg} with the feature kept");
        }
        for arg in [r"C:\Users", "--settings=about", "--pick", "--select", "--background", "shell:RecycleBinFolder"] {
            assert!(!refuses_arg_with(Some(arg), none), "{arg}");
        }
        assert!(!refuses_arg_with(None, none));
    }

    #[test]
    fn every_hidden_sub_page_names_its_feature_and_the_file_manager_stays() {
        use crate::settings_nav::SUBS;
        let hidden: Vec<Sub> = SUBS.iter().map(|i| i.sub).filter(|s| feature_of(*s).is_some()).collect();
        assert_eq!(hidden.len(), 19, "{hidden:?}");
        for keep in [Sub::WindowsExplorer, Sub::WindowsDialogs, Sub::AppearanceGlass, Sub::LookWindow, Sub::FilesArchives, Sub::FileSearch, Sub::About, Sub::GeneralStartup] {
            assert!(feature_of(keep).is_none(), "{keep:?}");
        }
    }

    #[test]
    fn the_overview_shows_directlook_and_no_chip_of_a_hidden_feature() {
        let chips: Vec<&str> = crate::settings_overview::FEATURES.iter().map(|f| f.0).filter(|id| shows_feature_chip_with(id, |_| false)).collect();
        assert_eq!(chips, ["directlook_enabled"]);
        for (id, ..) in crate::settings_overview::FEATURES {
            assert!(shows_feature_chip_with(id, |_| true), "{id} is sorted");
        }
    }

    #[test]
    fn the_toolbar_has_no_ferry_button_while_ferry_is_hidden() {
        assert!(!shows_toolbar_button_with("ferry", |_| false));
        assert!(shows_toolbar_button_with("ferry", |f| f == Feature::Ferry));
        for key in ["new", "copy", "share", "terminal", "settings"] {
            assert!(shows_toolbar_button_with(key, |_| false), "{key}");
        }
    }

    #[test]
    fn every_hidden_row_title_still_exists() {
        let en: std::collections::HashSet<&str> = crate::i18n_en::EN.iter().map(|(k, _)| *k).collect();
        for (title, _) in HIDDEN_ROWS {
            assert!(en.contains(title), "no longer a text of the app: {title}");
        }
    }
}
