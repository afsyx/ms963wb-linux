#!/usr/bin/env bash
# Derler, test eder ve dist/ altında AppImage üretir. GitHub Actions da yalnız bu betiği çalıştırır.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

OUT="dist/Havit-MS963WB-x86_64.AppImage"
APPDIR="dist/AppDir"
RUNTIME="dist/tools/runtime-x86_64-20251108"
RUNTIME_URL="https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64"
RUNTIME_SHA256="2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"

# Aynı kaynak, aynı araçlarla aynı dosyayı versin: yollar ve tarihler sabitlenir.
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct 2>/dev/null || echo 0)}"
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$PWD=. --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"

QMAKE="${QMAKE:-$(command -v qmake6 || command -v qmake)}"
export QMAKE
QT_LIBS="$("$QMAKE" -query QT_INSTALL_LIBS)"
QT_PLUGINS="$("$QMAKE" -query QT_INSTALL_PLUGINS)"
QT_QML="$("$QMAKE" -query QT_INSTALL_QML)"
export LD_LIBRARY_PATH="$QT_LIBS${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

cargo test --workspace --locked
cargo build --release --locked

rm -rf "$APPDIR"
for bin in havit-ms963wb ms963wb-cli havit-hold; do
    install -Dm755 "target/release/$bin" "$APPDIR/usr/bin/$bin"
done
install -Dm644 packaging/havit-hold.service "$APPDIR/usr/lib/systemd/user/havit-hold.service"
install -Dm644 packaging/havit-ms963wb.desktop "$APPDIR/usr/share/applications/havit-ms963wb.desktop"
install -Dm644 packaging/havit-ms963wb.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/havit-ms963wb.svg"
install -Dm644 LICENSE "$APPDIR/usr/share/licenses/havit-ms963wb/LICENSE"

# --- Qt: yalnız kullanılan eklentiler, QML modülleri ve bunların kütüphaneleri ---
plugins=(
    platforms/libqxcb.so platforms/libqoffscreen.so 'platforms/libqwayland*.so'
    xcbglintegrations/libqxcb-glx-integration.so xcbglintegrations/libqxcb-egl-integration.so
    wayland-shell-integration/libxdg-shell.so 'wayland-decoration-client/*.so'
    wayland-graphics-integration-client/libqt-plugin-wayland-egl.so
    platforminputcontexts/libcomposeplatforminputcontextplugin.so
    platforminputcontexts/libibusplatforminputcontextplugin.so
    imageformats/libqsvg.so
)
for p in "${plugins[@]}"; do
    for f in "$QT_PLUGINS"/$p; do
        [ -f "$f" ] || { echo "Qt eklentisi yok: $f" >&2; exit 1; }
        install -Dm755 "$f" "$APPDIR/usr/plugins/${f#"$QT_PLUGINS"/}"
    done
done
for m in QtQml QtQml/Models QtQml/WorkerScript QtQuick QtQuick/Window QtQuick/Templates QtQuick/Layouts \
    QtQuick/Controls QtQuick/Controls/impl QtQuick/Controls/Basic QtQuick/Controls/Basic/impl; do
    [ -d "$QT_QML/$m" ] || continue
    mkdir -p "$APPDIR/usr/qml/$m"
    find "$QT_QML/$m" -maxdepth 1 -type f ! -name '*.qmltypes' -exec cp -L {} "$APPDIR/usr/qml/$m/" \;
done
printf '[Paths]\nPrefix = ..\nPlugins = plugins\nQmlImports = qml\n' > "$APPDIR/usr/bin/qt.conf"

# Her masaüstünde bulunan ya da ekran kartı sürücüsüyle uyumlu olması gerekenler sistemden kullanılır
# (AppImage projesinin ortak dışlama listesinden).
system='^(ld-linux.*|lib(c|m|dl|rt|pthread|resolv|util|gcc_s|stdc\+\+|z|expat|com_err|GL|EGL|GLX|GLdispatch|OpenGL|drm|gbm|X11|X11-xcb|xcb|fontconfig|freetype|harfbuzz|fribidi|uuid|wayland-.*|gpg-error|p11-kit))\.so'
mkdir -p "$APPDIR/usr/lib"
find "$APPDIR/usr/bin/havit-ms963wb" "$APPDIR/usr/plugins" "$APPDIR/usr/qml" -type f \( -name '*.so' -o -name havit-ms963wb \) \
    -exec ldd {} + > dist/ldd.txt
if grep 'not found' dist/ldd.txt; then exit 1; fi
awk '$2 == "=>" { print $1, $3 }' dist/ldd.txt | sort -u | while read -r name path; do
    [[ $name =~ $system ]] || install -Dm755 "$path" "$APPDIR/usr/lib/$name"
done
rm -f dist/ldd.txt
find "$APPDIR/usr" -type f \( -name '*.so' -o -name '*.so.*' -o -name havit-ms963wb \) | while read -r f; do
    patchelf --set-rpath "\$ORIGIN/$(realpath --relative-to="$(dirname "$f")" "$APPDIR/usr/lib")" "$f"
done

ln -s usr/bin/havit-ms963wb "$APPDIR/AppRun"
ln -s usr/share/applications/havit-ms963wb.desktop "$APPDIR/havit-ms963wb.desktop"
ln -s usr/share/icons/hicolor/scalable/apps/havit-ms963wb.svg "$APPDIR/havit-ms963wb.svg"
ln -s havit-ms963wb.svg "$APPDIR/.DirIcon"

if ! echo "$RUNTIME_SHA256  $RUNTIME" | sha256sum --check --status 2>/dev/null; then
    mkdir -p "$(dirname "$RUNTIME")"
    curl -fsSL -o "$RUNTIME" "$RUNTIME_URL"
    echo "$RUNTIME_SHA256  $RUNTIME" | sha256sum --check
fi

rm -f dist/app.squashfs
# mksquashfs tarihleri SOURCE_DATE_EPOCH'tan alır.
mksquashfs "$APPDIR" dist/app.squashfs -root-owned -noappend -no-progress -quiet -comp zstd -Xcompression-level 19
cat "$RUNTIME" dist/app.squashfs > "$OUT"
chmod 755 "$OUT"
rm -f dist/app.squashfs
(cd dist && sha256sum "$(basename "$OUT")" > "$(basename "$OUT").sha256")

ls -lh "$OUT"
cat "$OUT.sha256"
