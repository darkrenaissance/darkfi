#!/bin/bash
set -e

# Download and install appimagetool into your PATH
# https://github.com/AppImage/appimagetool/releases/tag/continuous

VERSION="${VERSION:-0.4}"
DIST_DIR="darkfi_${VERSION}"

APPDIR=DarkFi.AppDir/
rm -fr "$APPDIR"
mkdir "$APPDIR"
cp darkfi.desktop "$APPDIR"

cp ../../data/res/mipmap-xxxhdpi/ic_launcher.png "$APPDIR/darkfi.png"
cp ../../darkfi-app.linux "$APPDIR/AppRun"
cp -r ../../assets "$APPDIR"
appimagetool "$APPDIR" DarkFi-x86_64.AppImage

rm -rf "${DIST_DIR}"
mkdir -p "${DIST_DIR}"
cp ../../darkfi-app.linux "${DIST_DIR}/darkfi-app"
cp -r ../../assets "${DIST_DIR}/"
cat > "${DIST_DIR}/README.txt" <<EOF
DarkFi App v${VERSION}

To run: ./darkfi-app
EOF
zip -r "${DIST_DIR}.zip" "${DIST_DIR}"
rm -rf "${DIST_DIR}"
echo "Created: ${DIST_DIR}.zip"
