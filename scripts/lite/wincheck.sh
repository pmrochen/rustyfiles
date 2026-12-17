#!/usr/bin/env bash
# Checks that the Windows build compiles, from Linux (a cloud session or the lite sync job), without linking or running it.
# It needs the MSVC headers, which it fetches with xwin into /opt/xwin the first time,
# and LLVM's clang-cl. Windows CI on the pull request is still the real test; this only catches compile errors early.
#
#   scripts/lite/wincheck.sh                 # rf-app, rf-dialog, rf-core
#   scripts/lite/wincheck.sh -p rf-win ...   # other packages, other cargo check arguments
set -euo pipefail

X="${XWIN_DIR:-/opt/xwin}"
# Fetched the first time only (about 630 MB from Microsoft's download servers, a few minutes), not by the environment's setup
# script: most runs of the daily sync find no new release and never get here.
if [ ! -d "$X/sdk" ]; then
    rustup target add x86_64-pc-windows-msvc
    command -v xwin >/dev/null || cargo install --locked xwin
    xwin --accept-license splat --output "$X"
fi
CLANG_CL="$(command -v clang-cl || command -v clang-cl-18 || true)"
[ -n "$CLANG_CL" ] || { echo "wincheck: clang-cl not found" >&2; exit 2; }

T=x86_64_pc_windows_msvc
export "CC_$T=$CLANG_CL" "CXX_$T=$CLANG_CL" "AR_$T=llvm-lib"
export CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=lld-link
FLAGS="--target=x86_64-pc-windows-msvc -Wno-unused-command-line-argument /imsvc$X/crt/include /imsvc$X/sdk/include/ucrt /imsvc$X/sdk/include/um /imsvc$X/sdk/include/shared"
export "CFLAGS_$T=$FLAGS" "CXXFLAGS_$T=$FLAGS"
# its own target folder, so a Linux build in the same checkout is not rebuilt from scratch afterwards
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target/wincheck}"

if [ $# -eq 0 ]; then set -- -p rf-app -p rf-dialog -p rf-core; fi
exec cargo check --target x86_64-pc-windows-msvc "$@"
