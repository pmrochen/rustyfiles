"""lite-check: what an upstream sync changed in the places lite cares about (docs/lite/inventory.md, section 4; LITE.md).

    python scripts/lite/check.py            # compare the tree with scripts/lite/surface.txt; exit code 1 if anything needs a look
    python scripts/lite/check.py --update   # write the tree's surface back into surface.txt (keeps every keep/hide already set)

The tree's "surface" is read from the source with plain text matching, no build needed, so it runs anywhere (Linux, the sync job):

  sub      a Settings sub-page (`enum Sub` in settings_nav.rs)                         sorted: keep / hide
  arg      a command-line argument ("--name" text in rf-app, rf-win and rf-startup)    sorted: keep / hide
  setting  a field of the shared `Settings` struct                                    sorted: keep / hide
  crate    a member of the Cargo workspace                                            sorted: keep / hide
  platform a system upstream's release.yml builds for (windows, macos, linux)          sorted: keep / hide
  reach    a file that reaches outside lite's window: a global hotkey or hook, a tray
           icon, a scheduled task, its own network client (rules 2, 4 and 5)           sorted: keep / hide
  gate     how often a file of upstream's calls into lite's modules (`lite::`)        a count
  name     how often a file names the full app's program, DLL, app ID or repository   a count

Items that were there when lite started (upstream 1.3.0) are marked `seen`: they were sorted with their feature in the inventory.
A new item is written as `new` by --update and fails the check until it is changed to `keep` or `hide` by the rules of the
inventory's section 5 (and, for `hide`, actually hidden in lite.rs). A `gate` count that went down means a sync lost one of lite's
switches (a conflict resolved with upstream's side), the one mistake that otherwise shows only on a real window. A `name` count that
went up means upstream added a place that names its own program, which lite may need to name its own instead.

A `platform` marked keep must be built by lite's own lite-release.yml too: Linux joins lite with the first stable upstream
release that builds it (docs/lite/inventory.md, section 9), and from then on the check fails if lite stops building it.

Two cross-checks against lite.rs: a sub-page marked `hide` is one that `feature_of` maps to a feature, and the other way round; and
every file lite owns is still there.
"""
import pathlib
import re
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SURFACE = ROOT / "scripts" / "lite" / "surface.txt"
APP = ROOT / "crates" / "rf-app" / "src"

SORTED = ("sub", "arg", "setting", "crate", "platform", "reach")
COUNTED = ("gate", "name")
STATUSES = ("seen", "keep", "hide", "new")

# The files lite added. Their own mentions of lite and of the full app's names are not counted: they are lite's, not upstream's.
OWN = [
    "crates/rf-app/src/lite.rs",
    "crates/rf-app/src/lite_texts.rs",
    "crates/rf-core/src/lite.rs",
    "crates/rf-win/src/lite.rs",
    "crates/rf-linux/src/lite.rs",
    "packaging/linux/lite/build.sh",
    ".github/workflows/lite-release.yml",
    "docs/lite/inventory.md",
    "LITE.md",
    "scripts/lite/check.py",
    "scripts/lite/surface.txt",
    "scripts/lite/wincheck.sh",
    "tools/lite/make_assets.py",
    "crates/rf-app/assets/lite/rustyfiles-lite.ico",
]

# What "reaches outside the window" looks like in the code (inventory, section 5, rules 2, 4 and 5).
REACH = {
    "hotkey": re.compile(r"\bRegisterHotKey\b"),
    "hook": re.compile(r"\bSetWindowsHookEx[AW]?\b"),
    "tray": re.compile(r"\bShell_NotifyIcon[AW]?\b"),
    "task": re.compile(r"\bITaskService\b|\bschtasks\b"),
    "net": re.compile(r"\bureq::|\breqwest::|\bWinHttpOpen\b"),
}

# The full app's own names: its program, its dialog DLL, its app ID, its repository.
FULL_NAME = re.compile(r"\brustyfiles\.exe\b|\brustyfiles_dialog\.dll\b|\bvelopack\.rustyfiles\b(?!-)|gelenmedya/rustyfiles")

# How a release workflow shows that it builds for a system.
PLATFORM = {
    "windows": re.compile(r"runs-on:\s*windows-"),
    "macos": re.compile(r"runs-on:\s*macos-"),
    "linux": re.compile(r"packaging/linux/|runs-on:\s*ubuntu-[^\n]*\n(?:[^\n]*\n){0,3}\s*container:"),
}
WORKFLOWS = ROOT / ".github" / "workflows"

GATE = re.compile(r"\blite::")
ARG = re.compile(r'"(--[a-z][a-z0-9-]*)=?')


def rust_files(*dirs):
    for d in dirs:
        yield from sorted((ROOT / d).rglob("*.rs"))


def rel(p):
    return p.relative_to(ROOT).as_posix()


def read(p):
    return p.read_text(encoding="utf-8", errors="replace")


def block(text, start):
    """The lines of the `{ ... }` block that opens on the line matching `start` (top-level items, closed by a `}` in column 0)."""
    m = re.search(start, text, re.M)
    if not m:
        return None
    end = text.find("\n}", m.end())
    return text[m.end():end]


def platforms(workflow):
    """The systems a release workflow builds for."""
    path = WORKFLOWS / workflow
    text = read(path) if path.exists() else ""
    return {name for name, pat in PLATFORM.items() if pat.search(text)}


def surface():
    """{(kind, key): value}: value is None for the sorted kinds and a count for the counted ones."""
    items = {}
    nav = block(read(APP / "settings_nav.rs"), r"^pub enum Sub \{")
    if nav is None:
        sys.exit("lite-check: `pub enum Sub` not found in settings_nav.rs; the check needs updating")
    for name in re.findall(r"^\s+([A-Z][A-Za-z0-9]*),", nav, re.M):
        items[("sub", name)] = None
    # (the settings moved into their own crate, rf-settings, in 1.3.3; rf-app's settings.rs before)
    st = None
    for f in (ROOT / "crates" / "rf-settings" / "src" / "lib.rs", APP / "settings.rs"):
        if f.exists() and st is None:
            st = block(read(f), r"^pub struct Settings \{")
    if st is None:
        sys.exit("lite-check: `pub struct Settings` not found in rf-settings or settings.rs; the check needs updating")
    for name in re.findall(r"^\s+pub ([a-z_][a-z0-9_]*):", st, re.M):
        items[("setting", name)] = None
    cargo = read(ROOT / "Cargo.toml")
    members = re.search(r"^members\s*=\s*\[(.*?)\]", cargo, re.M | re.S)
    for m in re.findall(r'"([^"]+)"', members.group(1) if members else ""):
        items[("crate", m.rsplit("/", 1)[-1])] = None
    for name in platforms("release.yml"):
        items[("platform", name)] = None
    own = set(OWN)
    for p in rust_files("crates/rf-app/src", "crates/rf-win/src", "crates/rf-startup/src", "crates/rf-settings/src"):
        if rel(p) in own:
            continue
        for a in ARG.findall(read(p)):
            items[("arg", a)] = None
    for p in rust_files("crates"):
        r = rel(p)
        if r in own or r.startswith("crates/rf-mac/"):
            continue
        text = read(p)
        for what, pat in REACH.items():
            if pat.search(text):
                items[("reach", f"{r}:{what}")] = None
        if n := len(GATE.findall(text)):
            items[("gate", r)] = n
        if n := len(FULL_NAME.findall(text)):
            items[("name", r)] = n
    return items


def load():
    """The baseline: {(kind, key): status or count}."""
    base = {}
    for i, line in enumerate(read(SURFACE).splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        kind, key, value = line.split()
        if kind in COUNTED:
            value = int(value)
        elif kind not in SORTED or value not in STATUSES:
            sys.exit(f"surface.txt:{i}: cannot read {line!r}")
        base[(kind, key)] = value
    return base


def hidden_subs():
    """The sub-pages lite.rs maps to a feature (`Sub::Name` before `=> Feature::` in `feature_of`)."""
    body = block(read(APP / "lite.rs"), r"^fn feature_of\(")
    if body is None:
        sys.exit("lite-check: `fn feature_of` not found in lite.rs; the check needs updating")
    return set(re.findall(r"Sub::([A-Za-z0-9]+)", body))


HEADER = """\
# lite-check's record of upstream's surface (scripts/lite/check.py explains each kind). One item per line: kind, key, value.
# seen = there when lite started (upstream 1.3.0), sorted with its feature in docs/lite/inventory.md
# keep / hide = sorted by the rules of the inventory's section 5 at a later sync
# new = written by --update, not sorted yet: change it to keep or hide (hide it in lite.rs first)
# gate and name lines are counts; --update rewrites them.
"""


def write(base, now):
    out = [HEADER]
    for kind in SORTED + COUNTED:
        keys = sorted(k for (kd, k) in now if kd == kind)
        if not keys:
            continue
        out.append("")
        for k in keys:
            value = now[(kind, k)] if kind in COUNTED else base.get((kind, k), "new")
            out.append(f"{kind} {k} {value}")
    SURFACE.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")


def main():
    update = "--update" in sys.argv[1:]
    now = surface()
    base = load() if SURFACE.exists() else {}
    problems, notes = [], []

    for path in OWN:
        if not (ROOT / path).exists() and path != "scripts/lite/surface.txt":
            problems.append(f"lite's own file is missing: {path}")

    for (kind, key), value in sorted(now.items()):
        old = base.get((kind, key))
        if kind in COUNTED:
            old = old or 0
            if value < old and kind == "gate":
                problems.append(f"gate: {key} calls lite {value} times, {old} before: a switch of lite's may have been lost")
            elif value > old and kind == "name":
                problems.append(f"name: {key} names the full app {value} times, {old} before: should lite name its own here?")
            elif value != old:
                notes.append(f"{kind}: {key} {old} -> {value}")
        elif old is None or old == "new":
            problems.append(f"{kind}: {key} is new upstream: sort it (keep or hide) by the inventory's section 5")
    for (kind, key), old in sorted(base.items()):
        if (kind, key) not in now:
            if kind == "gate":
                problems.append(f"gate: {key} no longer calls lite ({old} before): a switch of lite's may have been lost")
            elif kind == "sub" and old == "hide":
                problems.append(f"sub: {key} is gone upstream; take it out of lite.rs")
            else:
                notes.append(f"{kind}: {key} is gone upstream")

    built = platforms("lite-release.yml")
    for (kind, key), value in sorted(base.items()):
        if kind == "platform" and value == "keep" and key not in built:
            problems.append(f"platform: {key} is marked keep, but lite-release.yml does not build it")

    hidden = hidden_subs()
    for (kind, key), value in sorted(base.items()):
        if kind != "sub" or (kind, key) not in now:
            continue
        if value == "hide" and key not in hidden:
            problems.append(f"sub: {key} is marked hide, but lite.rs (`feature_of`) does not hide it")
        if value in ("seen", "keep") and key in hidden:
            problems.append(f"sub: {key} is hidden in lite.rs, but marked {value} in surface.txt")

    for n in notes:
        print("  " + n)
    for p in problems:
        print("! " + p)
    if update:
        write(base, now)
        print(f"lite-check: wrote {rel(SURFACE)}; new items are marked `new` until you sort them")
        return 0
    if problems:
        print(f"lite-check: {len(problems)} to look at (LITE.md says what to do with each kind)")
        return 1
    print("lite-check: nothing new")
    return 0


if __name__ == "__main__":
    sys.exit(main())
