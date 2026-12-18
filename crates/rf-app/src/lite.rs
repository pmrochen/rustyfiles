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
    /// The speed test.
    SpeedTest,
    /// "Buy me a coffee" and "star on GitHub" prompts (About credits rustyfiles instead).
    Donate,
    /// The quick search window over other programs and its global shortcut (searching inside the window stays).
    HyperSearch,
    /// The folder organizer's rules.
    Organizer,
    /// The administrator helper (a scheduled task).
    AdminHelper,
    /// The global shortcut that stops a USB drive.
    UsbHotkey,
}

/// The features lite has after all (none yet: a feature moves here when you say "keep this one").
const KEPT: &[Feature] = &[];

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
        Sub::DockGeneral | Sub::DockLeft | Sub::DockMiddle | Sub::DockRight => Feature::Dock,
        Sub::Desktop => Feature::Desktop,
        Sub::Addons => Feature::Addons,
        Sub::Ferry => Feature::Ferry,
        Sub::Organizer => Feature::Organizer,
        Sub::Admin => Feature::AdminHelper,
        Sub::Speed => Feature::SpeedTest,
        _ => return None,
    })
}

/// Whether Settings lists the sub-page `sub`.
pub fn shows_sub(sub: Sub) -> bool {
    feature_of(sub).is_none_or(has)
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
        a if crate::snip::is_arg(Some(a)) => Feature::Snip,
        a if crate::cursor_blur::is_arg(Some(a)) => Feature::HyperMouse,
        a if a == crate::quick_search::LAUNCH_ARG => Feature::HyperSearch,
        a if a == crate::downloads_view::LAUNCH_ARG || a.starts_with("--hd-follow=") => Feature::HyperDownload,
        _ => return false,
    };
    !has(feature)
}

/// The Settings rows of hidden features on pages lite keeps, by their titles (Turkish source texts, as `t!` takes them). A test
/// checks that each still exists upstream: a renamed row would show again unseen.
const HIDDEN_ROWS: &[(&str, Feature)] = &[
    ("Windows kabuğu olarak rustyfiles (deneysel)", Feature::Shell),
    ("Aç / Kaydet penceresinde de HyperGlass", Feature::HyperGlass),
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
        for arg in ["--dock", "--shell", "--no-window", "--shell-probe", "--shell-restart", "--desktop-preview", "--switcher-preview", "--bar-preview", "--snip", "--cursor-blur", "--quick-search", "--downloads", "--hd-follow=12"] {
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
        assert_eq!(hidden.len(), 13, "{hidden:?}");
        for keep in [Sub::Integration, Sub::LookWindow, Sub::FilesArchives, Sub::FileSearch, Sub::About, Sub::GeneralStartup] {
            assert!(feature_of(keep).is_none(), "{keep:?}");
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
