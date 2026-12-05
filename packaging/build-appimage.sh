#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${ROOT_DIR}/build-release"
APPDIR="${ROOT_DIR}/dist/AppDir"
TOOLS_DIR="${ROOT_DIR}/dist/tools"
OUT_APPIMAGE="${ROOT_DIR}/dist/Havit-MS963WB-x86_64.AppImage"

mkdir -p "${TOOLS_DIR}"
rm -rf "${APPDIR}"

# 1. Build Release
cmake -B "${BUILD_DIR}" -S "${ROOT_DIR}" -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_INSTALL_PREFIX=/usr
cmake --build "${BUILD_DIR}"
ctest --test-dir "${BUILD_DIR}" --output-on-failure

# 2. Install into AppDir
DESTDIR="${APPDIR}" cmake --install "${BUILD_DIR}"

# 3. Copy only minimal required Qt6 plugins (avoid KDE kimg_* bloat & optional deps)
QMAKE_BIN="${QMAKE:-$(command -v qmake6 || command -v qmake)}"
QT_PLUGINS_DIR="$("${QMAKE_BIN}" -query QT_INSTALL_PLUGINS)"
mkdir -p "${APPDIR}/usr/plugins"

copy_plugin_dir() {
    local sub="$1"
    local pattern="$2"
    if [ -d "${QT_PLUGINS_DIR}/${sub}" ]; then
        mkdir -p "${APPDIR}/usr/plugins/${sub}"
        for f in "${QT_PLUGINS_DIR}/${sub}"/${pattern}; do
            [ -f "$f" ] && cp -L "$f" "${APPDIR}/usr/plugins/${sub}/"
        done
    fi
}

copy_plugin_dir "platforms" "libqwayland*.so"
copy_plugin_dir "platforms" "libqxcb.so"
copy_plugin_dir "wayland-shell-integration" "*.so"
copy_plugin_dir "wayland-decoration-client" "*.so"
copy_plugin_dir "wayland-graphics-integration-client" "*.so"
copy_plugin_dir "xcbglintegrations" "*.so"
copy_plugin_dir "imageformats" "libqsvg.so"
copy_plugin_dir "iconengines" "libqsvgicon.so"
copy_plugin_dir "platformthemes" "libqxdgdesktopportal.so"

cat > "${APPDIR}/usr/bin/qt.conf" <<'EOF'
[Paths]
Plugins = ../plugins
EOF

# 4. Acquire linuxdeploy + AppImage runtime if missing
LINUXDEPLOY="${TOOLS_DIR}/linuxdeploy-x86_64.AppImage"
RUNTIME_FILE="${TOOLS_DIR}/runtime-x86_64"
if [ ! -x "${LINUXDEPLOY}" ]; then
    curl -fsSL -o "${LINUXDEPLOY}" \
        "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage"
    chmod +x "${LINUXDEPLOY}"
fi
if [ ! -f "${RUNTIME_FILE}" ]; then
    curl -fsSL -o "${RUNTIME_FILE}" \
        "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64"
fi

# 5. Bundle dependencies + build AppImage
export PATH="${TOOLS_DIR}:${PATH}"
export APPIMAGE_EXTRACT_AND_RUN=1
export LDAI_OUTPUT="${OUT_APPIMAGE}"
export LDAI_RUNTIME_FILE="${RUNTIME_FILE}"

DEPLOY_ARGS=(
    --appdir "${APPDIR}"
    --desktop-file "${APPDIR}/usr/share/applications/havit-ms963wb.desktop"
    --icon-file "${APPDIR}/usr/share/icons/hicolor/scalable/apps/havit-ms963wb.svg"
)
while IFS= read -r -d '' so; do
    DEPLOY_ARGS+=(--library "$so")
done < <(find "${APPDIR}/usr/plugins" -type f -name '*.so' -print0)

# Deploy shared libs for binary + plugins, then generate AppImage
"${LINUXDEPLOY}" "${DEPLOY_ARGS[@]}" --output appimage

ls -lh "${OUT_APPIMAGE}"
echo "AppImage hazır: ${OUT_APPIMAGE}"
