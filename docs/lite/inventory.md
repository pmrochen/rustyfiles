# rustyfiles lite: feature inventory and rules (draft for discussion)

Base: upstream `v1.3.0` (`e8df0b4`, 2026-12-17). Sizes are lines of Rust; "refs" is how many other
files of `rf-app` call into the feature, which is roughly how many places a switch-off has to touch.

Status of each line: **Keep**, **Hide** (switched off and invisible in lite), or **Decide** (your call).
Proposals are mine; the two fixed points are yours: **Open/Save dialogs and DirectLook stay.**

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

**Decided (2026-12-17): lite's DLL has its own file name**, `rustyfiles-lite_dialog.dll`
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

**Open question:** the switches live in the shared settings file. If dialogs are on and the full app
holds them, lite's Settings should show "on, held by rustyfiles" with a button to take them over,
not a plain switch.

---

## 3. Feature inventory

### 3.1 Windows replacement (the experimental half of the app)

| Feature | Code | Size | Refs | What it does to the system | Proposal |
|---|---|---|---|---|---|
| **Dock**: Start panel, apps, tray, control centre, notifications, calendar, weather, HyperIsland, brightness | `rf-app/src/dock/`, `dock_page.rs`; much of `rf-win` (`dock/`, `tray_wire/`, `trayhost/`, `sysstatus/`, `winkey/`, `weather*.rs`) | 47,500 in rf-app, a share of 77,500 in rf-win | 36 | Hides the taskbar, catches the Win key, takes over tray icons, calls a weather service | **Hide** (compile out) |
| **Desktop** drawn by rustyfiles | `rf-app/src/shell/desktop/`, `desktop_page.rs`; `rf-win/src/desktop/` | part of 14,500 | 18 | Covers the Windows desktop | **Hide** (compile out) |
| **As the Windows shell** + shellguard | `shell/`, `shellless.rs`, `rf-win/src/shell_switch.rs`, crate `rf-shellguard` (11,500) | | | Writes Winlogon `Shell`; starts no Explorer | **Hide** (compile out, no `rustyfiles-shellguard.exe` in the package) |
| Alt+Tab switcher, keyboard layer | `shell/switcher`, `shell/keylayer.rs`; `rf-win/src/switcher/` | | | Global keyboard hooks | **Hide** |
| Screen snip + OCR | `snip/` (2,000), `rf-win/src/snip/`, `ocr.rs` | 2,000 | 8 | Win+Shift+S hook (in shell mode) | **Hide** |
| Taskbar preview (`--bar-preview`) | `taskbar_preview.rs` | 190 | 1 | none | **Hide** |
| "How rustyfiles runs" card | `run_mode.rs` | | | Picks between window / tray / Dock / shell | **Keep, reduced**: only the modes lite has |
| **HyperGlass** backdrop | `glass.rs`, `glass_watch.rs`, `liquid.rs`, crate `rf-glass` (13,100) | 2,000 + 13,100 | 38 | Captures the screen behind the window | **Hide** (experimental; 38 refs, so hidden in the UI first, compiled out later if it pays) |
| **HyperMouse** (pointer blur) | `cursor_blur.rs` | 250 | 4 | Draws over the whole screen | **Hide** |
| New Year decorations | `seasonal.rs` | (with donate) 600 | 15 | none (decorates the Dock) | **Hide** (goes with the Dock) |

### 3.2 Network, add-ons, extra programs

| Feature | Code | Size | Refs | What it does | Proposal |
|---|---|---|---|---|---|
| **Ferry** (send to other PCs) | `ferry.rs`, crate `rf-nearby` (tokio, quinn, rustls, rcgen, mdns-sd) | 1,200 + 2,500 | 5 | Network server on the LAN, firewall prompt | **Hide** (compile out; the largest network stack in the tree) |
| **HyperDownload**, Downloads page, torrent choice | `hyperdownload.rs`, `hd_history.rs`, `downloads_view.rs`, `torrent_choice.rs` | 2,300 | 8 | Downloads and runs a separate program; browser native-messaging hosts | **Hide** |
| **Add-ons store** (HyperTask, inalterm, community) | `addons.rs`, `addons_page.rs` | 2,600 | 8 | Downloads and runs programs | **Hide** |
| Themes market | `themes_market.rs` (shown inside the add-ons page) | 230 | 1 | Downloads themes from upstream's `themes.json` | **Decide** (local themes stay either way) |
| **Speed test** | `bench.rs`, `bench_view.rs`, crate part of `rf-win/src/bench.rs` | 2,400 | 3 | Runs other file managers; can post a result to rustyfiles.com | **Hide** |
| "Buy me a coffee" strip | `donate.rs` | | 15 | Messages quote the speed test | **Hide** (and credit upstream in About instead) |
| Seer as the Space previewer | `seer.rs` | small | | Hands files to a third-party app | **Decide** (an alternative to DirectLook; harmless, off by default) |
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

### 3.4 Your call

| Feature | Code | Size | Why it could go | Why it could stay | My lean |
|---|---|---|---|---|---|
| **Convert** (right-click › Convert, the format ring, `rustyfiles convert`) | `convert_*.rs` (2,200), crate `rf-convert` (10,400: symphonia, flacenc, lofty, calamine, xlsxwriter, markdown, webp …) | large dependency set | Biggest single block of dependencies that is not Windows-specific; a "lite" download would shrink | It is a file-manager feature, runs only when asked | **Decide**: the main size lever after Dock and Ferry |
| **Quick search** (Alt+Space, apps and Windows' settings) | `quick_search.rs`, `search_kinds.rs`, `search_pipe.rs` (3,100) | | Global hotkey, a launcher more than a file manager | Searches files too; off until used? | Keep, global hotkey off by default in lite |
| **Organizer** (rules that move and rename) | `organizer/` (3,000), `rf-core/src/organize` | | Rules that run on their own are background work | Off by default upstream already | Keep, automatic runs hidden |
| **Background / tray mode** (stay running after the last window) | `background.rs`, `last_window.rs` | | Runs with no window open | Faster opening; needed if Win+E is set to lite | Keep, off by default |
| **Admin helper** (`rf-elevate`, a scheduled task) | `admin_helper.rs`, crate `rf-elevate` (2,400) | | Installs a scheduled task with admin rights | Used by disk usage, properties, stopped drives | **Decide** |
| **USB stop hotkey** | `usb_hotkey.rs` (250) | | Global hotkey | Off by default, tiny | Hide |
| **Let scripts read the open folders** | `state_api.rs` (150) | | Opens a pipe | Off by default, tiny, useful | Keep |
| **Default file manager** (folders, Win+E, This PC) | `rf-win/src/default_fm.rs` | | One program only (section 2) | Core file-manager role | Keep, with the rule of section 2 |
| Quick setup on Home, tips, notices | `suggest.rs`, `notices.rs` | | Suggest features lite does not have | | Keep, but filtered to lite's features |
| App icon choice | `app_icon.rs` | | | Small | Keep |

---

## 4. How a feature is taken out

1. **Hide or compile out.** Compile out (a Cargo feature, `default = ["full"]` on upstream's side
   of the code, lite builds `--no-default-features --features lite`) when it removes a crate or a big
   block: Dock + desktop + shell, Ferry (`rf-nearby`), HyperGlass (`rf-glass`), shellguard, possibly
   Convert. Hide otherwise: the code stays, every entry point is switched off.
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
   glance what lite hides, and `scripts/lite-check` can test that nothing outside it mentions a
   hidden feature's entry point.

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

## 7. Still open

1. The "Decide" lines of 3.2 and 3.4 (Convert, themes market, Seer, admin helper).
2. Lite-only fix releases between upstream releases: a version like `1.3.0-lite.1` would be read as
   a beta by the app's own update check (a hyphen marks a beta upstream). Proposal: lite's version
   is upstream's version; a lite-only fix waits for the next upstream release or is sent upstream.
3. Code signing: upstream signs through SignPath with its own certificate. Lite's releases are
   unsigned at first (SmartScreen will warn), unless you have a certificate.
4. The ARM64 build: upstream ships one; does lite?
5. The macOS app: out of scope for lite (Windows only)?
