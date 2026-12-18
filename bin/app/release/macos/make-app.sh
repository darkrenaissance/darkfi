#!/bin/bash
set -e

VERSION="${VERSION:-0.4}"
DIST_DIR="darkfi_${VERSION}"

APPDIR=DarkFi.app/
rm -fr "$APPDIR"
mkdir "$APPDIR"
cp -r Contents "$APPDIR"

cp ../../darkfi-app.macos "$APPDIR/darkfi"
cp ../../data/res/mipmap-xxxhdpi/ic_launcher.png "$APPDIR/darkfi.png"
cp -r ../../assets "$APPDIR"

hdiutil create -volname DarkFi -srcfolder "$APPDIR" -ov -format UDZO darkfi.dmg

rm -rf "${DIST_DIR}"
mkdir -p "${DIST_DIR}"
cp ../../darkfi-app.macos "${DIST_DIR}/darkfi-app"
cp -r ../../assets "${DIST_DIR}/"
cat > "${DIST_DIR}/README.txt" <<EOF
DarkFi App v${VERSION}

To run: ./darkfi-app
EOF
zip -r "${DIST_DIR}.zip" "${DIST_DIR}"
rm -rf "${DIST_DIR}"
echo "Created: ${DIST_DIR}.zip"
