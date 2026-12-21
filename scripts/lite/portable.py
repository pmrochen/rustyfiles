#!/usr/bin/env python3
"""Whether lite's Windows portable zips go out (Paweł, 2026-12-21).

rustyfiles' own x64 Portable.zip is flagged on VirusTotal, and lite's with it. Until upstream's is clean again, lite's releases
carry no Windows portable zip (x64 and ARM64 alike): the installers and the Linux packages only. lite-release.yml leaves them out
of a new release, and lite-portable.yml takes them off the releases already out and puts them back once upstream's are clean.

  portable.py clean <upstream tag>   prints clean=true or clean=false (for $GITHUB_OUTPUT), the reasons on stderr
  portable.py strip-notes            release notes on stdin, without the portable zips' VirusTotal rows, on stdout

"Clean" means: upstream's release <tag> has its Windows portable zips, and VirusTotal knows each of them with no engine that
calls it malicious. Anything else (no zip, no VT_API_KEY, VirusTotal does not know the file or does not answer) keeps them out:
when in doubt, out. Needs GH_TOKEN (gh, to download upstream's files) and VT_API_KEY.
"""

import glob
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

UPSTREAM = "gelenmedya/rustyfiles"


def why(msg: str) -> None:
    print(msg, file=sys.stderr)


def vt_stats(sha: str, key: str):
    req = urllib.request.Request(f"https://www.virustotal.com/api/v3/files/{sha}", headers={"x-apikey": key})
    for attempt in range(3):
        try:
            with urllib.request.urlopen(req, timeout=120) as r:
                return json.load(r)["data"]["attributes"].get("last_analysis_stats")
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
            if e.code != 429:
                why(f"VirusTotal answered {e.code}")
                return None
        except (urllib.error.URLError, TimeoutError) as e:
            why(f"VirusTotal did not answer: {e}")
        time.sleep(20)  # the free key allows 4 requests a minute
    return None


def clean(tag: str) -> bool:
    key = os.environ.get("VT_API_KEY", "")
    if not key:
        why("no VT_API_KEY: the portable zips stay out")
        return False
    with tempfile.TemporaryDirectory() as d:
        got = subprocess.run(["gh", "release", "download", tag, "--repo", UPSTREAM, "--dir", d, "--pattern", "*-win-*Portable.zip"],
                             capture_output=True, text=True)
        # (Windows only: upstream's macOS zip, rustyfiles-osx-Portable.zip, has nothing to do with lite's)
        zips = sorted(glob.glob(os.path.join(d, "*Portable.zip")))
        if got.returncode != 0 or not zips:
            why(f"{UPSTREAM} {tag} has no portable zip to look at ({got.stderr.strip()}): they stay out")
            return False
        ok = True
        for z in zips:
            sha = hashlib.sha256(open(z, "rb").read()).hexdigest()
            stats = vt_stats(sha, key)
            name = os.path.basename(z)
            if stats is None:
                why(f"{name}: VirusTotal has no result for {sha}")
                ok = False
            elif stats.get("malicious", 0) > 0:
                why(f"{name}: flagged by {stats['malicious']} engines (https://www.virustotal.com/gui/file/{sha}/detection)")
                ok = False
            else:
                why(f"{name}: no engine flags it")
            time.sleep(16)
        return ok


def strip_notes(body: str) -> str:
    # the table rows lite-virustotal.yml wrote for the zips ("| `rustyfiles-lite-win-x64-Portable.zip` | [...](...) |")
    return re.sub(r"(?m)^\|\s*`[^`]*Portable\.zip`\s*\|.*\n?", "", body)


def main() -> int:
    if len(sys.argv) == 3 and sys.argv[1] == "clean":
        print(f"clean={'true' if clean(sys.argv[2]) else 'false'}")
        return 0
    if len(sys.argv) == 2 and sys.argv[1] == "strip-notes":
        sys.stdout.write(strip_notes(sys.stdin.read()))
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
