#!/bin/bash
# SPDX-License-Identifier: BSD-3-Clause
set -euo pipefail
cd "$(dirname "$0")"
export CI=true
: "${APPLE_SIGNING_IDENTITY:?Set the Developer ID Application identity}"
: "${APPLE_TEAM_ID:?Set the Apple developer team}"
: "${APPLE_ID:?Set the developer account}"
: "${APPLE_PASSWORD:?Set the app-specific password}"
[[ "$APPLE_SIGNING_IDENTITY" == "Developer ID Application: "* && "$APPLE_SIGNING_IDENTITY" == *"($APPLE_TEAM_ID)" ]] || exit 1
export APPLE_SIGNING_IDENTITY APPLE_TEAM_ID APPLE_ID APPLE_PASSWORD
# Use an existing notarytool credential profile for the disk image.
: "${NOTARY_PROFILE:?Set the Keychain profile used by notarytool}"
npm test
for target in aarch64-apple-darwin x86_64-apple-darwin; do
  bundle="src-tauri/target/$target/release/bundle"
  npm run build -- --target "$target" --bundles app,dmg -- --locked
  shopt -s nullglob
  apps=("$bundle"/macos/*.app)
  images=("$bundle"/dmg/*_"$(node -p 'require("./package.json").version')"_*.dmg)
  [[ ${#apps[@]} == 1 && ${#images[@]} == 1 ]] || exit 1
  codesign --verify --deep --strict "${apps[0]}"
  codesign -dv --verbose=4 "${apps[0]}" 2>&1 | grep -Fx "TeamIdentifier=$APPLE_TEAM_ID"
  xcrun stapler validate "${apps[0]}"
  spctl --assess --type execute "${apps[0]}"
  dmg="${images[0]}"
  codesign --force --timestamp --sign "$APPLE_SIGNING_IDENTITY" "$dmg"
  xcrun notarytool submit "$dmg" --keychain-profile "$NOTARY_PROFILE" --wait
  xcrun stapler staple "$dmg"
  codesign --verify --strict "$dmg"
  xcrun stapler validate "$dmg"
  spctl --assess --type open --context context:primary-signature "$dmg"
  echo "Verified $dmg"
done
