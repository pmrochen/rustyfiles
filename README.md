<p align="center">
  <img alt="rustyfiles lite" src="crates/rf-app/assets/lite/rustyfiles-lite.svg" width="112">
</p>

<h1 align="center">rustyfiles lite</h1>

<p align="center">
  <b>The file manager of <a href="https://github.com/gelenmedya/rustyfiles">rustyfiles</a>, and nothing else.</b><br>
  Same engine, same speed, same window. Without the parts that replace Windows,<br>
  talk to the network or install other programs.
</p>

<p align="center">
  <a href="https://github.com/pmrochen/rustyfiles/releases/latest"><img alt="Latest version" src="https://img.shields.io/github/v/release/pmrochen/rustyfiles?label=download&labelColor=232326&color=ff7a2a"></a>
  <img alt="Windows 11, x64 and ARM64" src="https://img.shields.io/badge/Windows_11-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

rustyfiles lite is a build of [rustyfiles](https://github.com/gelenmedya/rustyfiles) by Özer Güzel
and its contributors. Every line of the file manager is theirs: lite only switches off what is not a
file manager, gives the program its own name, and installs beside rustyfiles instead of over it.

Everything about how rustyfiles works, how fast it is and what it can do is in
[rustyfiles' own README](https://github.com/gelenmedya/rustyfiles#readme).

Something wrong with lite, or an idea for it? Open an [issue here](https://github.com/pmrochen/rustyfiles/issues). A problem
that rustyfiles has too belongs in [rustyfiles' issues](https://github.com/gelenmedya/rustyfiles/issues), where it can be
fixed for both.

## What lite is

> A file manager and nothing else: it changes no part of Windows except the roles you give it
> (default file manager, Open/Save dialogs), runs nothing when no window is open unless you ask,
> talks to the network only to update itself and when you open something remote, and installs nothing
> beyond itself.

**Kept**, as rustyfiles has it: browsing with tabs, sessions and dual panes, every view, file
operations with undo, archives that open like folders, search inside the window, the preview pane,
**DirectLook** on <kbd>Space</kbd>, the **Open/Save dialogs** in other programs, default file manager
and <kbd>Win</kbd>+<kbd>E</kbd>, Convert, bookmarks, tags, layouts, themes, the keymap, network
shares, FTP and SFTP, 49 languages, and updates.

**Left out** (switched off and not shown in Settings):

| Feature | Why |
|---|---|
| The Dock, the desktop, rustyfiles as the Windows shell, the Alt+Tab switcher, screen snip | They replace parts of Windows |
| HyperGlass, HyperMouse, the New Year decorations | They draw over or capture the screen |
| HyperSearch (the quick search window over other programs) and its global shortcut | A global hotkey and a window outside the file manager. Searching inside the window stays |
| Ferry (sending files to other PCs) | A network server on your LAN |
| HyperDownload, the add-ons store, the themes market | They download and run other programs, or fetch from rustyfiles' site |
| The speed test | It runs other file managers and can post a result online |
| The Nightly update channel | Its builds are the full rustyfiles' |
| The Organizer, the admin helper, the USB stop hotkey | Background rules, a scheduled task with administrator rights, a global hotkey |

New features of rustyfiles are sorted into kept or left out by the same sentence, with the rules in
[docs/lite/inventory.md](docs/lite/inventory.md).

## Install

Download the installer from [Releases](https://github.com/pmrochen/rustyfiles/releases/latest):
`rustyfiles-lite-win-x64-Setup.exe` for most PCs, `rustyfiles-lite-win-arm64-Setup.exe` for Windows on
ARM. A portable zip is there too, except while rustyfiles' own portable zip is flagged on VirusTotal.
Windows 11 is required.

The installer is **not code-signed**. If Windows says "Windows protected your PC", click
**More info**, then **Run anyway**. No administrator password is needed; installed copies update
themselves from this repository's releases.

## Beside rustyfiles

rustyfiles lite is a program of its own: `rustyfiles-lite.exe`, installed in
`%LOCALAPPDATA%\rustyfiles-lite`, with its own Start menu entry, taskbar icon, updates and
DirectLook. You can have both installed and open at the same time.

They **share your settings, bookmarks, tags, layouts and folder history**. A setting changed in one
is there in the other. lite never removes the settings of the features it leaves out, so rustyfiles
keeps them as they were.

Windows lets only one program hold some roles. For the **default file manager** and the
**Open/Save dialogs**, the program that you switched the role on in last keeps it; the other one does
not take it back when it starts. lite's Settings shows which program holds the dialogs, with a button
to take them over.

**Open/Save dialogs in other programs fail or crash** after lite's files were removed without an
uninstall? Starting lite again fixes it. If it no longer starts, this PowerShell command gives every
program Windows' own dialog back:

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

**Uninstall** like any app, from Windows Settings › Apps.

## Versions

lite's version is the rustyfiles release it is built from: `lite-v1.3.0` is rustyfiles 1.3.0. Only
stable releases of rustyfiles are followed, not betas, and there are no releases of lite in between:
a fix that only lite needs waits for the next rustyfiles release.

## Build from source

You need [Rust](https://rustup.rs) 1.95 or newer and the Visual Studio Build Tools with the
"Desktop development with C++" workload.

```powershell
git clone -b lite https://github.com/pmrochen/rustyfiles
cd rustyfiles
cargo run --release -p rf-app --bin rustyfiles-lite
```

The `lite` branch is rustyfiles' release, merged in, plus lite's own commits. Underneath, the crates
and most names are still rustyfiles' (`rf-*`, `RUSTYFILES_*`).

## Privacy

Like rustyfiles, lite has no telemetry. rustyfiles' [privacy policy](PRIVACY.md) lists every
connection the program can make; in lite, the ones that belong to features it leaves out are never
made, and updates come from this repository's releases instead of rustyfiles'.

## Thanks

To Özer Güzel and everyone who works on [rustyfiles](https://github.com/gelenmedya/rustyfiles), and
to the projects it [thanks](https://github.com/gelenmedya/rustyfiles#thanks). If you like the file
manager, [buy its developer a coffee](https://www.buymeacoffee.com/ozerguzel) or
[sponsor them](https://github.com/sponsors/gelenmedya).

## License

MIT, see [LICENSE](LICENSE): the copyright is rustyfiles'. lite's changes are under the same license.
