#!/bin/bash
set -e

VERSION="${VERSION:-0.4}"
DIST_DIR="darkfi_${VERSION}"
INSTALLER="darkfi-win64-${VERSION}-installer.exe"

# Authenticode signing via Azure Artifact Signing (using jsign).

require_tools() {
    for tool in "$@"; do
        if ! command -v "${tool}" >/dev/null 2>&1; then
            echo "error: signing requested but '${tool}' not found on PATH" >&2
            exit 1
        fi
    done
}

sign_file() {
    jsign sign \
        --storetype TRUSTEDSIGNING \
        --keystore "${AZURE_SIGNING_ENDPOINT}" \
        --alias "${AZURE_SIGNING_ACCOUNT}/${AZURE_SIGNING_CERT_PROFILE}" \
        "$1"
}

# how many of the six signing variables are set
n=0
for v in "$AZURE_SIGNING_ENDPOINT" "$AZURE_SIGNING_ACCOUNT" \
         "$AZURE_SIGNING_CERT_PROFILE" "$AZURE_TENANT_ID" \
         "$AZURE_CLIENT_ID" "$AZURE_CLIENT_SECRET"; do
    if [ -n "$v" ]; then n=$((n + 1)); fi
done

case $n in
    0)
        STATE=UNSIGNED
        echo "WARNING: no signing credentials, building UNSIGNED release artifacts" >&2
        ;;
    6)
        require_tools jsign osslsigncode
        STATE=SIGNED
        echo "Signing: enabled (Azure Artifact Signing)"
        ;;
    *)
        echo "error: signing partially configured ($n of 6 signing variables set)" >&2
        exit 1
        ;;
esac

rm -rf "${DIST_DIR}"
mkdir -p "${DIST_DIR}"

# Copy binary
cp "../../darkfi-app.exe" "${DIST_DIR}/darkfi-app.exe"

if [ "${STATE}" = "SIGNED" ]; then
    # Sign the exe before packaging so the zip and installer ship signed
    sign_file "${DIST_DIR}/darkfi-app.exe"
    osslsigncode verify -in "${DIST_DIR}/darkfi-app.exe"
fi

# Copy assets
cp -r ../../assets "${DIST_DIR}/"

# Create README
cat > "${DIST_DIR}/README.txt" <<EOF
DarkFi App v${VERSION}

To run: double-click darkfi-app.exe
EOF

# Create ZIP
zip -r "${DIST_DIR}.zip" "${DIST_DIR}"
echo "Created: ${DIST_DIR}.zip (${STATE})"

# Create NSIS installer
makensis -DVERSION="${VERSION}" -DDIST_DIR="${DIST_DIR}" \
    -DOUTPUT_FILE="${INSTALLER}" \
    installer.nsi

if [ "${STATE}" = "SIGNED" ]; then
    # The installer only exists after makensis
    sign_file "${INSTALLER}"
    osslsigncode verify -in "${INSTALLER}"
fi

echo "Created: ${INSTALLER} (${STATE})"
rm -rf "${DIST_DIR}"
