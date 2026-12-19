#!/usr/bin/env bash
# Builds rustyfiles lite's Linux packages from this tree, for the machine's own architecture (x86_64 or aarch64): a Debian package,
# an RPM and an AppImage. Lite's copy of upstream's packaging/linux/build-*.sh, which stay as upstream has them so a sync never
# conflicts there (docs/lite/inventory.md, section 9).
#
# Usage: packaging/linux/lite/build.sh [deb] [rpm] [appimage]     (none: all three)
# Output: target/linux-lite/rustyfiles-lite-linux-<arch>.{deb,rpm,AppImage}
#
# Every name differs from the full rustyfiles', so both install side by side: the program /usr/bin/rustyfiles-lite (a link to
# /usr/lib/rustyfiles-lite/, where DirectLook sits beside it, since the app finds DirectLook next to its own file and
# /usr/bin/directlook is the full app's), the desktop entry com.rustyfiles.lite.linux.desktop (the window's app id, and the name
# mimeapps.list gives the default file manager: rf_core::lite::linux), the icon rustyfiles-lite. Settings and data are shared
# with the full app, as on Windows.
#
# Needs dpkg-deb for the .deb, rpmbuild for the .rpm, and curl and sha256sum for the AppImage tooling (cached in
# $APPIMAGE_TOOLS_DIR, or ~/.cache/rustyfiles-appimage).
set -euo pipefail

ROOT="$(cd "$(dirname "$(readlink -f "$0")")/../../.." && pwd)"
cd "$ROOT"
HERE=packaging/linux/lite

WANT=("$@")
[ ${#WANT[@]} -eq 0 ] && WANT=(deb rpm appimage)

ARCH="$(uname -m)"
case "$ARCH" in
  x86_64) DEB_ARCH=amd64 ;;
  aarch64) DEB_ARCH=arm64 ;;
  *) echo "lite packages: no packages for $ARCH" >&2; exit 2 ;;
esac

VER="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
# Debian and RPM order a pre-release before the final release with '~' (1.3.0~beta.1 < 1.3.0)
PKGVER="${VER/-/\~}"
NAME=rustyfiles-lite
DESKTOP=com.rustyfiles.lite.linux.desktop
OUT="$ROOT/target/linux-lite"
mkdir -p "$OUT"

cargo build --release --locked -p rf-app --bin rustyfiles-lite --bin directlook

# stage <root>: the installed files under <root> (/usr/...), as every package has them
stage() {
  local r="$1"
  rm -rf "$r"
  install -d "$r/usr/bin" "$r/usr/lib/$NAME" "$r/usr/share/applications" "$r/usr/share/icons/hicolor/256x256/apps" \
    "$r/usr/share/icons/hicolor/scalable/apps" "$r/usr/share/doc/$NAME"
  install -m 755 "target/release/$NAME" "$r/usr/lib/$NAME/$NAME"
  install -m 755 target/release/directlook "$r/usr/lib/$NAME/directlook"
  ln -s "../lib/$NAME/$NAME" "$r/usr/bin/$NAME"
  install -m 644 "$HERE/$DESKTOP" "$r/usr/share/applications/$DESKTOP"
  install -m 644 "crates/rf-app/assets/lite/$NAME.png" "$r/usr/share/icons/hicolor/256x256/apps/$NAME.png"
  install -m 644 "crates/rf-app/assets/lite/$NAME.svg" "$r/usr/share/icons/hicolor/scalable/apps/$NAME.svg"
  install -m 644 packaging/linux/copyright "$r/usr/share/doc/$NAME/copyright"
}

build_deb() {
  local s="$OUT/deb/${NAME}_${PKGVER}_${DEB_ARCH}"
  stage "$s"
  install -d "$s/DEBIAN"
  cat > "$s/DEBIAN/control" <<CONTROL
Package: $NAME
Version: ${PKGVER}
Architecture: ${DEB_ARCH}
Maintainer: Paweł Mrocheń <https://github.com/pmrochen/rustyfiles/issues>
Installed-Size: $(du -sk "$s/usr" | cut -f1)
Depends: libc6, libgcc-s1, libxcb1, libxau6, libxdmcp6, libxcb-xkb1, libxkbcommon0, libxkbcommon-x11-0, libbsd0, libmd0, libvulkan1, mesa-vulkan-drivers | vulkan-icd, libwayland-client0, libwayland-egl1, libegl1, fontconfig, fonts-dejavu-core | fonts-noto-core | fonts-liberation2 | fonts-liberation
Recommends: libglib2.0-bin, xdg-utils, gvfs-backends
Section: utils
Priority: optional
Homepage: https://github.com/pmrochen/rustyfiles
Description: A file manager and nothing else, made from rustyfiles
  rustyfiles lite is rustyfiles without the parts that are not a file manager.
  It installs beside rustyfiles and shares its settings.
CONTROL
  dpkg-deb --root-owner-group --build "$s" "$OUT/$NAME-linux-$ARCH.deb"
}

build_rpm() {
  local top="$OUT/rpmbuild"
  rm -rf "$top"
  install -d "$top/SPECS" "$top/RPMS"
  stage "$OUT/rpm-root"
  # (the spec takes the staged tree as it is; a 64-bit library is named the same way on x86_64 and aarch64)
  cat > "$top/SPECS/$NAME.spec" <<SPEC
%global debug_package %{nil}
%global __os_install_post %{nil}
Name:           $NAME
Version:        ${PKGVER}
Release:        1%{?dist}
Summary:        A file manager and nothing else, made from rustyfiles
License:        MIT
URL:            https://github.com/pmrochen/rustyfiles
Requires:       libvulkan.so.1()(64bit)
Requires:       libwayland-client.so.0()(64bit)
Requires:       libwayland-egl.so.1()(64bit)
Requires:       libEGL.so.1()(64bit)
Requires:       fontconfig
Requires:       font(dejavusans)
Recommends:     (mesa-vulkan-drivers or libvulkan_intel or libvulkan_radeon or libvulkan_lvp)
Recommends:     /usr/bin/gio
Recommends:     /usr/bin/xdg-open

%description
rustyfiles lite is rustyfiles without the parts that are not a file manager.
It installs beside rustyfiles and shares its settings.

%install
mkdir -p %{buildroot}
cp -a "$OUT/rpm-root/." %{buildroot}/

%files
/usr/bin/$NAME
/usr/lib/$NAME
/usr/share/applications/$DESKTOP
/usr/share/icons/hicolor/256x256/apps/$NAME.png
/usr/share/icons/hicolor/scalable/apps/$NAME.svg
/usr/share/doc/$NAME
SPEC
  local extra=()
  [ -n "${RPM_DIST:-}" ] && extra=(--define "dist $RPM_DIST")
  rpmbuild -bb --define "_topdir $top" --target "$ARCH" "${extra[@]}" "$top/SPECS/$NAME.spec"
  cp "$(find "$top/RPMS" -name '*.rpm' | head -n1)" "$OUT/$NAME-linux-$ARCH.rpm"
}

build_appimage() {
  local tools="${APPIMAGE_TOOLS_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/rustyfiles-appimage}"
  mkdir -p "$tools"
  # The AppImage tool and the runtime it puts in front of the image: named releases, checked against their SHA-256 (as upstream's
  # build-appimage.sh does, with the same releases; the aarch64 sums were taken from the same release pages)
  local tool_sha runtime_sha
  case "$ARCH" in
    x86_64)
      tool_sha=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
      runtime_sha=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d ;;
    aarch64)
      tool_sha=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158
      runtime_sha=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444 ;;
  esac
  local tool="$tools/appimagetool-$ARCH.AppImage" runtime="$tools/runtime-$ARCH"
  fetch() {
    if [ ! -f "$2" ] || ! echo "$3  $2" | sha256sum -c --status; then
      curl -fsSL -o "$2" "$1"
      echo "$3  $2" | sha256sum -c
    fi
  }
  fetch "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-$ARCH.AppImage" "$tool" "$tool_sha"
  chmod +x "$tool"
  fetch "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-$ARCH" "$runtime" "$runtime_sha"

  local app="$OUT/appimage/RustyFilesLite.AppDir"
  rm -rf "$app"
  install -d "$app/usr/bin" "$app/usr/share/applications" "$app/usr/share/icons/hicolor/256x256/apps" \
    "$app/usr/share/icons/hicolor/scalable/apps" "$app/usr/share/doc/$NAME"
  # (both programs in usr/bin: DirectLook is found beside the app)
  install -m 755 "target/release/$NAME" "$app/usr/bin/$NAME"
  install -m 755 target/release/directlook "$app/usr/bin/directlook"
  install -m 644 "crates/rf-app/assets/lite/$NAME.png" "$app/usr/share/icons/hicolor/256x256/apps/$NAME.png"
  install -m 644 "crates/rf-app/assets/lite/$NAME.svg" "$app/usr/share/icons/hicolor/scalable/apps/$NAME.svg"
  install -m 644 packaging/linux/copyright "$app/usr/share/doc/$NAME/copyright"
  install -m 644 "crates/rf-app/assets/lite/$NAME.png" "$app/$NAME.png"
  cp "$app/$NAME.png" "$app/.DirIcon"
  # the root desktop entry is what AppImage integration installs: Exec is the bare program name, which AppRun resolves
  sed "s|^Exec=.*|Exec=$NAME %U|" "$HERE/$DESKTOP" > "$app/$DESKTOP"
  cp "$app/$DESKTOP" "$app/usr/share/applications/$DESKTOP"
  cat > "$app/AppRun" <<APPRUN
#!/bin/sh
HERE="\$(dirname "\$(readlink -f "\$0")")"
export PATH="\$HERE/usr/bin:\$PATH"
exec "\$HERE/usr/bin/$NAME" "\$@"
APPRUN
  chmod 755 "$app/AppRun"
  # APPIMAGE_EXTRACT_AND_RUN lets appimagetool run without FUSE, as on CI runners
  APPIMAGE_EXTRACT_AND_RUN="${APPIMAGE_EXTRACT_AND_RUN:-1}" ARCH="$ARCH" "$tool" \
    --no-appstream --runtime-file "$runtime" "$app" "$OUT/$NAME-linux-$ARCH.AppImage"
}

for w in "${WANT[@]}"; do
  case "$w" in
    deb) build_deb ;;
    rpm) build_rpm ;;
    appimage) build_appimage ;;
    *) echo "lite packages: unknown kind $w (deb, rpm, appimage)" >&2; exit 2 ;;
  esac
done
ls -l "$OUT"/$NAME-linux-*
