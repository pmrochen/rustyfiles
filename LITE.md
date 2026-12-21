# Keeping rustyfiles lite in step with rustyfiles

This is how the `lite` branch follows upstream ([gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles)), for whoever
does a sync: a person, or the sync job. What lite is and what it leaves out is in [docs/lite/inventory.md](docs/lite/inventory.md);
that document decides, this one says how.

## Branches and versions

- `main` mirrors upstream's `main` and carries nothing of lite's.
- `lite` is upstream's latest **stable** release plus lite's commits. It started at upstream's `v1.3.0`.
- Lite follows upstream's stable releases only (tags `vX.Y.Z`, no pre-releases), and its version is upstream's: upstream `v1.4.0`
  becomes `lite-v1.4.0`. There are no lite-only releases (inventory, section 7).
- Lite builds for Windows x64 and ARM64, and since 1.3.1 for Linux x86_64 and aarch64 (Debian package, RPM, AppImage; inventory,
  section 9).

## Where lite differs from upstream

Lite keeps its changes few and in its own files, so a merge seldom conflicts:

| Lite's own (upstream never touches these) | What it holds |
|---|---|
| `crates/rf-app/src/lite.rs` | Every "is this in lite" answer: the hidden features, Settings pages and rows, refused arguments, shared roles |
| `crates/rf-app/src/lite_texts.rs` | Lite's own interface texts, in every language |
| `crates/rf-core/src/lite.rs`, `crates/rf-win/src/lite.rs` | Lite's names (program, DLL, instance names) and who holds a role |
| `crates/rf-app/assets/lite/`, `tools/lite/` | Icon, wordmark, splash, and the tool that makes them |
| `.github/workflows/lite-release.yml` | Lite's release, on a `lite-v*` tag |
| `packaging/linux/lite/` | Lite's Linux packages (deb, rpm, AppImage), beside upstream's `packaging/linux/` |
| `crates/rf-linux/src/lite.rs` | What lite asks Linux about the full app beside it |
| `docs/lite/`, `scripts/lite/`, `LITE.md` | The inventory, the checks, this file |

Everywhere else lite changes lines in upstream's files: the gates and the names. Such a line calls into a `lite::` module
(`lite::has`, `rf_core::lite::EXE` …), or carries a comment beginning `(lite: ...)` that says why, or both, so a search for
`lite` finds it and it can be kept in a conflict. `git diff vX.Y.Z lite` (the last upstream release lite merged) shows them all. Two upstream files are lite's own copy:

- `README.md`: lite's README. In a conflict keep lite's (`git checkout --ours README.md`); the translated READMEs stay as upstream has them.
- `.github/workflows/ci.yml`: upstream's, except the two ARM64 artifact names (`rustyfiles-lite.exe`, `rustyfiles_lite_dialog.dll`).
  Take upstream's file and put those two names back.

Upstream's `release.yml` and `sign-test.yml` stay untouched and never run here.

## A sync, step by step

1. **A new stable release upstream.** Fetch its tag: `git fetch https://github.com/gelenmedya/rustyfiles tag vX.Y.Z`. Also
   bring `main` up to upstream's `main`.
2. **A branch for it.** From `lite`: `git switch -c sync/vX.Y.Z lite`, then `git merge --no-ff vX.Y.Z`.
3. **Conflicts.** Resolve each one keeping both sides: upstream's change, and lite's `(lite: ...)` lines on top of it. Never
   resolve a whole file with `--theirs` (that is how a gate gets lost), except the translations (`crates/rf-app/locales/*.json`,
   `i18n_en.rs`), which lite does not edit. `README.md` and `ci.yml`: as above.
4. **lite-check.** `python scripts/lite/check.py`. It compares the merged tree with `scripts/lite/surface.txt`, the record of
   upstream's surface at the last sync, and lists what needs a look (the script's header explains every kind):
   - **new `sub`, `arg`, `setting`, `crate`, `reach`:** something upstream added. Sort it by the rules of the inventory's
     section 5. To hide it, add it to `lite.rs` (a `Feature`, `feature_of`, `refuses_arg`, `HIDDEN_ROWS`, or a new gate at its
     entry point), with a test where the rule can break. A feature the rules cannot place is hidden and listed under
     "needs a decision".
   - **`gate` went down or is gone:** a switch of lite's was lost in the merge. Find it in the diff against `lite` and put it back.
   - **`name` went up:** upstream added a place that names its own program, DLL, app ID or repository. If lite must use its own
     name there (most places that start, find or register the program), use `rf_core::lite`'s constant.
   - **new `platform`:** upstream's release builds for a system lite does not have yet. Lite follows upstream onto a new platform
     in the same sync, as it did for Linux in 1.3.1 (inventory, section 9): mark it `keep` and build it in `lite-release.yml`. A
     `platform` marked `keep` that `lite-release.yml` does not build fails the check.
   - **lite's own file is missing**, or a `sub` marked `hide` that `lite.rs` does not hide: fix the tree, not the record.

   Then `python scripts/lite/check.py --update`, set each `new` item to `keep` or `hide`, and run the check again until it says
   "nothing new". Commit `surface.txt` with the sync.
5. **Compile for Windows.** `scripts/lite/wincheck.sh` catches compile errors from Linux; Windows CI on the pull request is the
   real test. Test builds see the full app on purpose (`lite::has` is true under `cfg(test)`), so upstream's tests pass unchanged;
   a test of upstream's that fails is not fixed, skipped or loosened on lite.
6. **Pull request into `lite`.** Title: `Lite follows rustyfiles X.Y.Z`. The body lists:
   - what upstream's release brings (a link to its release notes),
   - a platform lite starts building (Linux), with the package names,
   - every new feature lite **hides**, with the rule that hid it, so you can say "keep this one",
   - anything under **needs a decision**,
   - the conflicts and how each was resolved,
   - lite-check's output before and after.
7. **Merge** with a merge commit (no squash, so upstream's history stays as it is), as soon as CI passes. The sync merges by
   itself (Paweł, 2026-12-20: releases are fully automatic): what the rules hid is listed in the pull request and in the sync's
   report, and "keep this one" afterwards is a lite fix like any other. It waits for a person only when it cannot get CI green,
   or when a conflict cannot be resolved by the rules above.
8. **Release, by itself.** The merge's push to `lite` starts `lite-tag.yml`: a stable version in Cargo.toml with no `lite-vX.Y.Z`
   tag yet, and upstream's `vX.Y.Z` merged in, gets the tag, and the workflow starts `lite-release.yml` on it. That builds
   Windows x64 and ARM64 and Linux x86_64 and aarch64, packs `rustyfiles-lite`, scans with VirusTotal and publishes the release
   that installed copies update from, with upstream's release notes under lite's own lines, less any section of them that links to the full app's release
   files, such as "Which file to download" (Paweł, 2026-12-21; `scripts/lite/notes.py`, and `lite-notes.yml` for releases already out). Nothing needs pushing by hand.
   A tag with a hyphen (`lite-vX.Y.Z-test.1`), pushed by hand, is published as a pre-release, for trying the workflow.
   **Windows portable zips** go out only while upstream's own portable zips for that version are not flagged on VirusTotal
   (Paweł, 2026-12-21: upstream's x64 zip was flagged, and lite's with it). `scripts/lite/portable.py` is the rule;
   `lite-release.yml` leaves them off a new release, and `lite-portable.yml` takes them off the releases already out or puts
   them back once upstream's are clean (the zips are kept as workflow artifacts for 90 days).

## Scheduled tasks

- **Daily upstream sync** (6:43 Polish time): looks for a new stable upstream release and, when there is one, does steps 1 to 7.
  Step 8 follows from the merge. Most days it finds nothing and stops. Every day it also starts `lite-portable.yml`, so the
  portable zips come back as soon as upstream's are clean.
- **Weekly health check** (Monday 7:38): merges upstream's `main` (betas included) into a throwaway branch `lite-health` without
  touching `lite`, runs lite-check and CI on it, and checks the latest lite release. It reports only what needs attention, so
  conflicts and new features show up before the release that brings them.

## Lite's own fixes

A fix that is about lite (a gate, a name, a role) goes on `lite` by itself and ships with the next upstream release. A fix that
is not about lite is sent upstream, and lite gets it with the release that contains it.
