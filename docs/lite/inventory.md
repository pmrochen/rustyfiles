# rustyfiles lite: feature inventory and rules

Base: upstream `v1.3.0` (`e8df0b4`, 2026-12-17). Sizes are lines of Rust; "refs" is how many other
files of `rf-app` call into the feature, which is roughly how many places a switch-off has to touch.

Status of each line: **Keep** or **Hide** (switched off and invisible in lite). Agreed on 2026-12-17;
section 8 lists the decisions. Fixed from the start: **Open/Save dialogs and DirectLook stay.**

---

## 1. Lite in one sentence

> A file manager and nothing else: it changes no part of Windows except the roles you give it
> (default file manager, Open/Save dialogs), runs nothing when no window is open unless you ask,
> talks to the network only to update itself and when you open something remote, and installs nothing
> beyond itself.

Everything below follows from that sentence. It is also the test for upstream features that do not
exist yet (section 5).

---

## 2. Side by side with the full app

You want both installed together, sharing settings, history and local data.

### Shared (same file, same folder as the full app)

| What | Where | Note |
|---|---|---|
| Settings | `%APPDATA%\rustyfiles\settings.toml` | Safe: `settings_merge.rs` writes only the keys a process changed and keeps keys it does not know, under a session-wide lock (`Local\rustyfiles-settings-…`). That lock name must stay **the same** in lite. |
| Bookmarks, tags, layouts, folder columns, quick search picks, organizer rules, themes, icon themes, wallpapers | `%APPDATA%\rustyfiles\*.json` and subfolders | Same files. Lite never deletes a file that belongs to a hidden feature. |
| Folder history, folder sizes, thumbnails and other caches | `%LOCALAPPDATA%\rustyfiles\` | This is also the full app's install root (Velopack installs to `%LOCALAPPDATA%\<pack id>`). Uninstalling the full app removes it; everything in it can be rebuilt, so lite only loses caches and folder history. |
| DirectLook's settings | `%APPDATA%\rustyfiles\directlook.toml` | Same file. |

### Separate (lite gets its own)

| What | Today | Lite | Where it is set |
|---|---|---|---|
| Install folder | `%LOCALAPPDATA%\rustyfiles\current\` | `%LOCALAPPDATA%\rustyfiles-lite\current\` | Velopack pack id in `release.yml` (`vpk pack -u`) |
| Program file | `rustyfiles.exe` | `rustyfiles-lite.exe` | Cargo `[[bin]]` in `rf-app/Cargo.toml`, plus about 40 places in code that name the file (`default_fm.rs`, `startup/gate.rs`, `trayhost/relay.rs`, `rf-dialog/src/ipc.rs`, `update_splash.rs`, `lib.rs` …) |
| App ID (Start menu, taskbar grouping, notifications) | `velopack.rustyfiles` | `velopack.rustyfiles-lite` | `installer.rs:15` (`APP_ID`), follows the pack id |
| Update source | `github.com/gelenmedya/rustyfiles` releases | `github.com/pmrochen/rustyfiles` releases (`lite-v*`) | `installer.rs:13` (`REPO`) |
| Single instance (mutex + pipe) | `rustyfiles` | `rustyfiles-lite` | `rf-win/src/single_instance.rs:289` `instance_name()`, one function |
| State pipe for scripts | `rustyfiles-state-<user>-<session>` | `rustyfiles-lite-state-…` | `rf-win/src/statepipe.rs:29` |
| Open/Save dialog DLL copies | `%LOCALAPPDATA%\rustyfiles\dialog\<build>\` | `%LOCALAPPDATA%\rustyfiles-lite\dialog\<build>\` | `lib.rs:327` (`dialog_registration`) |
| Elevated helper (if kept) | task `rustyfiles helper <sid>`, pipe `rustyfiles-elevated-<sid>` | `rustyfiles-lite …` | `rf-elevate/src/lib.rs:57-63` |
| App Paths, "Open with" app registration | `rustyfiles.exe`, ProgID `rustyfiles.Archive` | lite's own names | `rf-win/src/default_fm.rs` |
| Name people see | rustyfiles | rustyfiles lite | window titles, About, installer title, toasts |

### Roles only one program can hold

Windows has one Open/Save dialog server, one default file manager and one handler per verb. Both
apps share the same switch in settings, but the registration points to one program.

**Problem found:** at every start, each copy re-points the dialog registration to its own DLL if it
points anywhere else (`DialogReg::Follow` → `rf_win::dialog_reg::point_to`, `rf-app/src/lib.rs:1343`
and `rf-win/src/dialog_reg.rs:68`), and deletes DLL copies that are not registered. With both
installed and the dialogs on, whichever app started last takes the dialogs, back and forth all day.
The default file manager does not have this problem: its repair (`rf-win/src/default_fm.rs:305`)
only acts when the registered program no longer exists.

**Upstream already avoids this for its portable copy** (`2fc82c268`, 2026-12-06, discussion 1208):
a portable copy started while an installed copy exists sets `registers` to false
(`rf-app/src/lib.rs:1319-1321`), so it never runs the start-up `Follow` and never takes the dialogs.
That check looks for `%LOCALAPPDATA%\rustyfiles\current\rustyfiles.exe` and only applies to the
portable copy, so it does not cover a second *installed* program; lite needs its own rule.

**Decided (2026-12-17): lite's DLL has its own file name**, `rustyfiles_lite_dialog.dll`
(`rf_win::dialog_reg::DLL_NAME` on the lite branch; `ours()` compares the file name), and its copies
live in `%LOCALAPPDATA%\rustyfiles-lite\dialog\`. The rule that follows: *the program you last
switched the dialogs on in keeps them.*

- The full app sees lite's registration as not its own: its start-up `Follow` and its updates leave
  it alone (`any_ours` is false, so no copy is made and nothing is re-pointed), `drop_dangling` never
  removes it, and `delete_old_copies` never reaches lite's folder. Its Settings switch reads "off"
  while lite holds the dialogs; switching it on there takes them back.
- Lite does the same towards the full app, with no change to its logic beyond the name and folder.
- Exception: a **fresh install** of the full app, or running its Setup again by hand, turns the
  dialogs on when they look off and the "turned off by hand" mark (`open-save-off`, in the shared
  settings folder) is absent (`installer.rs`, `dialogs_on_by_default`, issue 3007). That takes them
  from lite. Automatic updates do not. Lite's own fresh install behaves the same way towards the full
  app.
- Lite's Settings shows who holds the dialogs (lite, rustyfiles, or nobody) next to its switch.

**Done (Phase 3):** each switch reads "on" only while lite itself holds the role, and turning it on
takes the role over. When the full rustyfiles holds it, the card says so under the switch
(`lite_texts.rs`, `HeldByFull`). The same goes for the default file manager: lite's `is_enabled`,
`heal` and uninstall only count lite's own program, and Explorer windows are caught only while lite
holds the role. DirectLook: both programs' hooks see Space; lite's leaves it to the full app's
DirectLook while that one runs, and answers again once it is gone.

---

## 3. Feature inventory

### 3.1 Windows replacement (the experimental half of the app)

| Feature | Code | Size | Refs | What it does to the system | Proposal |
|---|---|---|---|---|---|
| **Dock**: Start panel, apps, tray, control centre, notifications, calendar, weather, HyperIsland, brightness | `rf-app/src/dock/`, `dock_page.rs`; much of `rf-win` (`dock/`, `tray_wire/`, `trayhost/`, `sysstatus/`, `winkey/`, `weather*.rs`) | 47,500 in rf-app, a share of 77,500 in rf-win | 36 | Hides the taskbar, catches the Win key, takes over tray icons, calls a weather service | **Hide** (candidate for leaving out of the build later) |
| **Desktop** drawn by rustyfiles | `rf-app/src/shell/desktop/`, `desktop_page.rs`; `rf-win/src/desktop/` | part of 14,500 | 18 | Covers the Windows desktop | **Hide** (candidate for leaving out of the build later) |
| **As the Windows shell** + shellguard | `shell/`, `shellless.rs`, `rf-win/src/shell_switch.rs`, crate `rf-shellguard` (11,500) | | | Writes Winlogon `Shell`; starts no Explorer | **Hide**; `rustyfiles-shellguard.exe` not shipped from the first release |
| Alt+Tab switcher, keyboard layer | `shell/switcher`, `shell/keylayer.rs`; `rf-win/src/switcher/` | | | Global keyboard hooks | **Hide** |
| Screen snip + OCR | `snip/` (2,000), `rf-win/src/snip/`, `ocr.rs` | 2,000 | 8 | Win+Shift+S hook (in shell mode) | **Hide** |
| Taskbar preview (`--bar-preview`) | `taskbar_preview.rs` | 190 | 1 | none | **Hide** |
| "How rustyfiles runs" card | `run_mode.rs` | | | Picks between window / tray / Dock / shell | **Keep, reduced**: only the modes lite has |
| **HyperGlass** backdrop | `glass.rs`, `glass_watch.rs`, `liquid.rs`, crate `rf-glass` (13,100) | 2,000 + 13,100 | 38 | Captures the screen behind the window | **Hide** (experimental; 38 refs, so hidden first, left out of the build later if it pays) |
| **HyperMouse** (pointer blur) | `cursor_blur.rs` | 250 | 4 | Draws over the whole screen | **Hide** |
| New Year decorations | `seasonal.rs` | (with donate) 600 | 15 | none (decorates the Dock) | **Hide** (goes with the Dock) |

### 3.2 Network, add-ons, extra programs

| Feature | Code | Size | Refs | What it does | Proposal |
|---|---|---|---|---|---|
| **Ferry** (send to other PCs) | `ferry.rs`, crate `rf-nearby` (tokio, quinn, rustls, rcgen, mdns-sd) | 1,200 + 2,500 | 5 | Network server on the LAN, firewall prompt | **Hide** (the largest network stack in the tree: early candidate for leaving out of the build) |
| **HyperDownload**, Downloads page, torrent choice | `hyperdownload.rs`, `hd_history.rs`, `downloads_view.rs`, `torrent_choice.rs` | 2,300 | 8 | Downloads and runs a separate program; browser native-messaging hosts | **Hide** |
| **Add-ons store** (HyperTask, inalterm, community) | `addons.rs`, `addons_page.rs` | 2,600 | 8 | Downloads and runs programs | **Hide** |
| Themes market | `themes_market.rs` (shown inside the add-ons page) | 230 | 1 | Downloads themes from upstream's `themes.json` | **Hide** (local themes and choosing one stay) |
| **Speed test** (since 1.3.5 in Settings › Diagnostics) | `bench.rs`, `bench_view.rs`, crate part of `rf-win/src/bench.rs` | 2,400 | 3 | Runs other file managers; can post a result to rustyfiles.com | **Hide** |
| "Buy me a coffee" strip | `donate.rs` | | 15 | Messages quote the speed test | **Hide** (and credit upstream in About instead). About's "Buy a coffee for the developer" row **stays**, as part of that credit (decided 2026-12-19) |
| Seer as the Space previewer | `seer.rs` | small | | Hands files to a program the user installed | **Keep** (off by default; part of the DirectLook settings) |
| Settings transfer (export/import) | `settings_transfer.rs` | | | local file, may fetch | **Keep** |

### 3.3 The file manager (proposed **Keep**)

Browsing (tabs, sessions, dual pane, every view, grouping, Photos view), file operations with undo,
status centre, context menu with Send to, drag and drop, bulk and multi rename, compare panes, shelf,
tags, bookmarks and bookmarks bar, sidebar groups, libraries, network shares, FTP and SFTP, cloud
folders, recycle bin view and settings, properties, hash panel, folder sizes, disk usage and
duplicates (1,400), archives (2,200 + crate `rf-archive`), preview pane, Git status column, command
palette, quick jump, address bar commands, layouts, keymap editor, toolbar layout, themes and icon
themes, 49 languages, the updater (pointed at lite's releases).

**DirectLook** (`look/`, `quicklook.rs`, `directlook.exe`, crates `rf-player`, `rustdecoder`,
`rf-jxl`; 11,300 + 24,000): **Keep**, as you asked. It is its own program, so lite ships
`directlook.exe` too, and it needs its own single-instance name (`look/ipc.rs:12`, `app_name()`) so
lite's and the full app's DirectLook do not answer each other's Space.

**Open/Save dialogs** (`picker.rs` 1,500, crate `rf-dialog`, `rf-win/src/dialog_reg.rs`): **Keep**,
with the rule of section 2.

### 3.4 Decided case by case

| Feature | Code | Size | Decision | Notes |
|---|---|---|---|---|
| **Convert** (right-click › Convert, the format ring, `rustyfiles convert`) | `convert_*.rs` (2,200), crate `rf-convert` (10,400) | 16 of the app's 634 crates are only its own (calamine, rust_xlsxwriter, flacenc, lofty, webp-lossy, `rf-jxl` …) | **Keep** for now | Measure what it adds to the download in Phase 3; it may be hidden or left out later. |
| **Quick search / HyperSearch** (the window over other apps: apps, files, bookmarks, web search, calculator) | `quick_search.rs`, `search_kinds.rs`, `search_pipe.rs`, `calc.rs` (3,100); hotkey in `rf-win/src/hotkey.rs` | | **Hide**, global shortcut never registered | On by default upstream (`quick_search: true`, Alt+Space). Nothing inside the main window opens it (only the hotkey and `quick_search::LAUNCH_ARG`). Searching inside the window stays: the toolbar search, quick jump (Ctrl+G), the command palette and the name index they use. |
| **Organizer** (rules that move and rename) | `organizer/` (3,000), `rf-core/src/organize` | | **Hide** | `rf-core` code stays (shared with macOS). Its rules file `organizer.json` is kept untouched. |
| **Admin helper** (`rf-elevate`, a scheduled task) | `admin_helper.rs`, crate `rf-elevate` (2,400) | | **Hide**, `rustyfiles-elevated.exe` not shipped | Without it the jobs that need the rights say so or Windows asks each time. Lite never uses the full app's helper task. |
| **Background / tray mode** | `background.rs`, `last_window.rs` | | **Keep**, off by default | Rule 6 of section 5 allows it when switched on. |
| **USB stop hotkey** | `usb_hotkey.rs` (250) | | **Hide** | Global hotkey. |
| **Let scripts read the open folders** | `state_api.rs` (150) | | **Keep** | Off by default; lite's own pipe name. |
| **Default file manager** (folders, Win+E, This PC) | `rf-win/src/default_fm.rs` | | **Keep** | A role only one program holds (section 2). |
| Quick setup on Home, tips, notices | `suggest.rs`, `notices.rs` | | **Keep, filtered** | Never suggest a hidden feature. |
| App icon choice | `app_icon.rs` | | **Keep** | |
| **"What's new" tab after an update** (new in 1.3.3) | `whats_new.rs`, `whats_new/<version>.toml` | | **Hide** (rule 8, added by the 1.3.3 sync) | It shows off the full app's new features, mostly ones lite leaves out, with links to their Settings pages. Its switch in About is hidden too; the record of the version it was shown for (`whats_new_seen`) stays the full app's. |
| **HyperDrive** (new in 1.3.4: cloud accounts through the add-on's own rclone, mounted as drive letters) | `hyperdrive/` | | **Hide** (rules 3, 4 and 5, added by the 1.3.4 sync) | An add-on, and add-ons are hidden; it runs another program and goes on the network. `hyperdrive::apply` never starts it, whatever the shared `hyperdrive_enabled` says, and the sidebar lists no accounts. |
| **Emoji panel on Win+.** (new in 1.3.4) | `emoji_panel/`, `shell/keylayer.rs` | | **Hide** (rule 2, added by the 1.3.4 sync) | It takes a Windows shortcut over. Its row in Settings › Shortcuts is hidden and the keyboard layer never claims it. |
| **Discord and review invitations on Home** (new in 1.3.4) | `suggest.rs` (`invitation`) | | **Hide** (rule 8, added by the 1.3.4 sync) | Prompts that come up on their own, as the star and coffee strips (`Feature::Donate`). Their records in the shared settings stay the full app's. |
| **Nightly update channel** (new in 1.3.5) | `installer.rs` (`NIGHTLY_REPO`), `settings_view.rs` (`update_channels`) | | **Hide** (rule 4, added by the 1.3.5 sync) | Its builds are the full app's, from a repository of their own: lite would install the full rustyfiles over itself. Not in the list, and a Nightly chosen by the full app in the shared settings counts as Stable (`Feature::Nightly`). |
| **rustyfiles on the taskbar** (new in 1.3.5) | `taskbar_pin.rs`, `rf-win/src/taskbar_pin.rs` | | **Keep** (decided 2026-12-29) | Asks Windows to pin the program beside File Explorer's icon; Windows asks first. The portable copy's Start shortcut, which Windows needs for that, is named after lite. `Feature::TaskbarPin`, in `KEPT`. |
| **The Settings Overview** (new in 1.3.5) | `settings_overview.rs` | | **Keep** (rule 9), without what belongs to hidden features (rule 3) | Its "Most asked" tiles and "Recently changed" rows of hidden pages, and its feature chips other than DirectLook's, are left out (`lite::shows_feature_chip`). |
| **Add-on pages** (new in 1.3.5: HyperDownload, HyperTask, inalterm, Hypersnip, HyperDrive) | `settings_nav.rs` | | **Hide** (rules 3 and 4, added by the 1.3.5 sync) | Each page sets up an add-on that installs another program; the Alt+Tab and Dock look pages go with the Dock (rule 3). |

---

## 4. How a feature is taken out

1. **Hide first, leave out of the build later.** The first lite release only hides: the code is
   built, every entry point is switched off. After that, with real download sizes from a release
   build, features are left out of the build (a Cargo feature that lite's build switches off) where it
   is easy, in this order: whole programs that are not shipped at all (`rustyfiles-shellguard.exe`,
   `rustyfiles-elevated.exe`), then crates with few call sites (Ferry's `rf-nearby`, HyperGlass's
   `rf-glass`, possibly `rf-convert`), and the Dock, desktop and shell (36 files call into them) only
   if the size it saves is worth the extra work at every sync.
2. **Entry points, not files.** Lite changes the places where a feature starts: Settings pages and
   rows (`settings_nav.rs`, `settings_view.rs`), menus and the command palette, keyboard shortcuts,
   start-up (`lib.rs`), Quick setup and tips. No file of a hidden feature is deleted, so upstream's
   changes to it merge without conflict.
3. **Settings survive.** The `Settings` struct is **never** cut down: every field stays, so a value
   written by the full app is read, kept and written back unchanged. (Even a field that lite did not
   know would survive, because `settings_merge.rs` keeps unknown keys, but keeping the struct whole
   means lite never has to rely on that.)
4. **Inert, not just invisible.** A hidden feature runs nothing: no thread, no hook, no timer, no
   registry write, no network call, even if its switch is on in the shared settings because the full
   app turned it on. Lite also never undoes what the full app registered for that feature (it does
   not "repair" the Winlogon shell, the Dock's taskbar state, and so on).
5. **One switch, one place.** All the "is this in lite" answers come from one module
   (`rf-app/src/lite.rs`: `pub fn has(feature) -> bool` or `cfg!` constants), so a sync can see at a
   glance what lite hides. `scripts/lite/check.py` (lite-check) lists what a sync added to upstream's surface (Settings
   pages and fields, arguments, crates, hooks and network clients) and any gate the merge lost; LITE.md says how a sync uses it.

## 5. Rules for upstream features that do not exist yet

The sync job sorts every new upstream feature (a new Settings row, menu item, page, hotkey, crate or
background job) with these rules, in order:

1. It is part of DirectLook or the Open/Save dialogs → **keep**.
2. It changes Windows outside rustyfiles' own windows (taskbar, desktop, shell, Start, cursor,
   global keyboard hook, other programs' windows) → **hide**.
3. It is part of a feature lite hides (a new Dock card, a new Ferry option) → **hide**.
4. It downloads or runs another program, or installs something (add-ons, helpers, scheduled tasks) →
   **hide**.
5. It talks to the network on its own (not because you opened something remote) → **hide**.
6. It runs while no window is open → **hide**, unless it is the background mode you switched on.
7. It is marked experimental or beta upstream → **hide** until upstream drops the mark.
8. It is promotion or decoration (donations, seasonal, "try this") → **hide**.
9. Anything else that works inside the file manager's window → **keep**.

And two rules for how a kept feature behaves:

10. **Defaults only towards off.** Lite may change an upstream default only to switch something
    off, never on. This is safe with the shared settings file: a value equal to the program's own
    default is not written, so the full app keeps its default and lite keeps its own, until you change
    the value in either one.
11. **Roles only one program can hold** (the Open/Save dialogs, the default file manager, a global
    shortcut, a file association) follow section 2: the program you last switched the role on in
    keeps it, neither takes it back by itself at start, and lite's Settings shows who holds it, with a
    button to take it over.

A new feature that falls under 2-8 is hidden in the same sync and named in the pull request, so you
can say "keep this one" afterwards. A new feature the rules cannot place (it fits two of them) is
**kept hidden** and listed under "needs a decision".

## 6. Branding (decided)

- Name: **rustyfiles lite**, small letters, as the upstream name is.
- A small "lite" on the logo (wordmark `assets/rustyfiles-wordmark.svg` via `tools/make_wordmark.py`)
  and on the installer splash (`assets/splash.gif` via `tools/splash/make_splash.py`, rendered in
  headless Chrome, which this environment has). The app icon (`rustyfiles.ico`) gets a distinct
  variant too, since at 16 px no text can be read: proposal, the same logo with a small badge or a
  different tint, so the two are told apart in the taskbar.
- `rustyfiles-lite.exe`; underneath, crate names, `rf-*`, `RUSTYFILES_*` variables and log names stay.
- README: a lite README (what lite is, what it leaves out and why, side-by-side install, credit and
  link to upstream, MIT license and copyright kept).
- About page: "rustyfiles lite is based on rustyfiles by Özer Güzel and contributors", link to upstream.
  Lite's own texts (the credit) are in `crates/rf-app/src/lite_texts.rs`, in every language the app has, and not in
  `i18n_en.rs` or `locales/*.json`, so a sync never conflicts in the translations. A new upstream language needs its line
  there (a test says so). Lite's issues are on this repository; the installer's publisher is Paweł Mrocheń.

## 7. Releases

- **Version:** lite's version is upstream's version (`1.3.0` → tag `lite-v1.3.0`). There are no
  lite-only releases: a lite-only fix waits for the next upstream release, and a fix that is not
  about lite is sent upstream.
- **Platforms:** Windows x64 and Windows on ARM64; Linux x86_64 and aarch64 since 1.3.1 (section 9). No macOS app (`macos/`,
  `crates/rf-mac` are left as upstream has them and are not built).
- **Code signing:** not at first (SmartScreen warns, as it does for upstream's unsigned builds); later.
- **Workflow:** `.github/workflows/lite-release.yml`, on a `lite-v*` tag. Upstream's `release.yml` stays as it is
  and never runs here (upstream's `v*` tags are not pushed to this repository). The release notes are upstream's
  for the same version under one line about lite: installed copies read them for the "important update" mark.
  `ci.yml` differs from upstream only in the two file names of its ARM64 artifact; `sign-test.yml` is not used.
- **README:** `README.md` is lite's own. When a sync brings upstream changes to it, lite's copy is kept
  (`git checkout --ours README.md`); the translated READMEs stay as upstream has them.

## 8. Decisions of 2026-12-17

1. Future upstream features are sorted by the rules of section 5, not by an allowlist.
2. Hide first; leave out of the build later where it is easy (section 4).
3. HyperSearch (quick search window, global shortcut): hidden. Searching inside the window stays.
4. Admin helper: hidden.
5. Convert: kept; its size is measured, and it may be hidden later.
6. Themes market: hidden.
7. Seer / DirectLook settings: kept.
8. Open/Save dialogs: lite's own DLL name, the last program switched on keeps them, a button in
   lite's Settings to take them over (section 2).
9. Rules 10 and 11 added to section 5.
10. The rest of the Hide list stays hidden.
11. Organizer: hidden. macOS: skipped. ARM64: included. Code signing: later. Version: upstream's.

## 9. Linux (decided 2026-12-19, built from 1.3.1)

Lite gets a Linux build as soon as a **stable** (not beta) upstream release ships one, in that release's sync. Upstream 1.3.1 was
the first (x86_64: Debian package, RPM, AppImage), and lite builds the same three for **x86_64 and aarch64** (Paweł,
2026-12-19). Upstream calls its Linux download "experimental"; that mark does not hold lite back (rule 7 is about features, not
about a platform).

How lite is built for Linux:

- **Packages:** `packaging/linux/lite/build.sh` (lite's own; upstream's `packaging/linux/build-*.sh` stay untouched) builds
  `rustyfiles-lite-linux-<arch>.deb`, `.rpm` and `.AppImage` for the machine it runs on. `lite-release.yml`'s `linux` job runs it in
  Ubuntu 20.04 (glibc 2.30, as upstream) on GitHub's x64 and ARM runners, and adds the files and their SHA-256 sums to the release.
  Linux copies do not update themselves (upstream's do not either).
- **Side by side with the full app:** the program is `/usr/bin/rustyfiles-lite`, a link into `/usr/lib/rustyfiles-lite/`, where
  DirectLook sits beside it (the app looks for DirectLook next to its own file, and `/usr/bin/directlook` is the full app's). The
  desktop entry is `com.rustyfiles.lite.linux.desktop`, which is also the window's app id and the name mimeapps.list gives the
  default file manager; the icon is `rustyfiles-lite`. The single-instance socket is `rustyfiles-lite`, so a launch of one never
  lands in the other. All of these are in `rf_core::lite::linux`; `rf-linux` and `linux_stubs.rs` name them.
- **Shared:** settings and data, as on Windows.
- **Roles (rule 11):** the default file manager is whichever desktop entry mimeapps.list names; lite's Settings tells lite, the
  full app or another program apart by it (`rf_core::lite::linux::default_fm_holder`). The Open/Save dialogs do not exist on Linux.
- **Hidden features** are the same on every platform: `lite.rs` decides for all. Whatever upstream adds only for Linux is sorted
  by section 5 like anything else.
- **lite-check** records `platform linux keep`: the check fails if `lite-release.yml` stops building Linux.
