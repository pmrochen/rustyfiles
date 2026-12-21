#!/usr/bin/env python3
"""lite's release notes: what of rustyfiles' notes must not come along (Paweł, 2026-12-21).

lite's notes carry upstream's notes for the same version, under lite's own lines (lite-release.yml). A section of them that
links to the full app's release files ("Which file to download" in 1.3.2: rustyfiles-win-Setup.exe and the rest on
gelenmedya/rustyfiles) is left out whole: those are not lite's files, and lite's own lines already say which file to take.

A section is a Markdown heading and everything under it up to the next heading of the same or a higher level (its own
subsections included). A line with such a link outside any section that goes is left out on its own.

  notes.py <file>    rewrites the file in place, without those sections
  notes.py -         the same from stdin to stdout
"""

import re
import sys

# a link to a file of a full rustyfiles release (".../releases/download/v1.3.2/..." or ".../releases/latest/download/...")
FULL_FILE = re.compile(r"github\.com/gelenmedya/rustyfiles/releases/(?:latest/)?download/", re.I)
HEADING = re.compile(r"^(#{1,6})[ \t]")


def strip(text: str) -> str:
    lines = text.splitlines(keepends=True)
    out = []
    i = 0
    while i < len(lines):
        m = HEADING.match(lines[i])
        if not m:
            out.append(lines[i])
            i += 1
            continue
        level = len(m.group(1))
        end = i + 1
        while end < len(lines):
            n = HEADING.match(lines[end])
            if n and len(n.group(1)) <= level:
                break
            end += 1
        section = lines[i:end]
        if any(FULL_FILE.search(line) for line in section):
            i = end
            continue
        # kept: its heading, then the rest looked at line by line (a subsection of it may still go)
        out.append(lines[i])
        i += 1
    # a link outside any heading's section (or under a heading written another way) goes on its own line
    kept = []
    for line in out:
        if FULL_FILE.search(line):
            print(f"notes.py: a line with a link to a full release file left out: {line.strip()[:120]}", file=sys.stderr)
            continue
        kept.append(line)
    return "".join(kept)


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    if sys.argv[1] == "-":
        sys.stdout.write(strip(sys.stdin.read()))
        return 0
    with open(sys.argv[1], encoding="utf-8-sig", newline="") as f:
        text = f.read()
    with open(sys.argv[1], "w", encoding="utf-8", newline="") as f:
        f.write(strip(text))
    return 0


if __name__ == "__main__":
    sys.exit(main())
