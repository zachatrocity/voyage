#!/usr/bin/env bash
# Applies Voyage's custom Android adaptive/legacy launcher icons and Cargo.toml
# version metadata onto the Dioxus 0.7.x generated Gradle project, then
# repackages the debug APK.
#
# Dioxus 0.7.3 hardcodes its default ic_launcher resources and versionCode=1 /
# versionName="1.0" inside `dx build --platform android`. Running this script
# right after `dx build --platform android` replaces those defaults and re-runs
# `./gradlew assembleDebug` (seconds only; Rust JNI libs are already built).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}"

GRADLEW="$(find "${TARGET_DIR}/dx" -type f -name "gradlew" -path "*/android/*" 2>/dev/null | head -n 1)"
if [[ -z "${GRADLEW}" ]]; then
    echo "error: could not locate Dioxus Android Gradle project under ${TARGET_DIR}/dx" >&2
    exit 1
fi

ANDROID_ROOT="$(dirname "${GRADLEW}")"
APP_DIR="${ANDROID_ROOT}/app"
RES_DIR="${APP_DIR}/src/main/res"
GRADLE_KTS="${APP_DIR}/build.gradle.kts"

# Extract [package].version from Cargo.toml (e.g. "2.0.0")
VERSION_NAME="$(awk -F'"' '/^version = "/ { print $2; exit }' "${REPO_ROOT}/Cargo.toml")"
if [[ -z "${VERSION_NAME}" ]]; then
    echo "error: could not parse version from ${REPO_ROOT}/Cargo.toml" >&2
    exit 1
fi

IFS='.' read -r VER_MAJOR VER_MINOR VER_PATCH _ <<< "${VERSION_NAME%%-*}"
VER_MAJOR="${VER_MAJOR:-0}"
VER_MINOR="${VER_MINOR:-0}"
VER_PATCH="${VER_PATCH:-0}"
VERSION_CODE=$(( VER_MAJOR * 10000 + VER_MINOR * 100 + VER_PATCH ))
if (( VERSION_CODE < 1 )); then
    VERSION_CODE=1
fi

echo "Applying Voyage Android branding to ${ANDROID_ROOT}"
echo "  versionName=${VERSION_NAME}  versionCode=${VERSION_CODE}"

# Remove Dioxus's default launcher icons so Gradle has no duplicate resources
rm -f \
    "${RES_DIR}/drawable/ic_launcher_background.xml" \
    "${RES_DIR}/drawable-v24/ic_launcher_foreground.xml" \
    "${RES_DIR}/mipmap-anydpi-v26/ic_launcher.xml" \
    "${RES_DIR}"/mipmap-*/ic_launcher.webp \
    "${RES_DIR}"/mipmap-*/ic_launcher.png \
    "${RES_DIR}"/mipmap-*/ic_launcher_background.png \
    "${RES_DIR}"/mipmap-*/ic_launcher_foreground.png

# Overlay Voyage adaptive + legacy launcher icons
cp -r "${REPO_ROOT}/android/res/." "${RES_DIR}/"

# Patch versionCode and versionName in generated build.gradle.kts
sed -i -E \
    -e "s/versionCode = [0-9]+/versionCode = ${VERSION_CODE}/" \
    -e "s/versionName = \"[^\"]+\"/versionName = \"${VERSION_NAME}\"/" \
    "${GRADLE_KTS}"

grep -E 'versionCode|versionName' "${GRADLE_KTS}"

# Repackage debug APK with custom icons and version metadata
chmod +x "${GRADLEW}"
(cd "${ANDROID_ROOT}" && ./gradlew assembleDebug)
