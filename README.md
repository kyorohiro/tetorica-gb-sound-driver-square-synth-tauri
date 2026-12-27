# Tetorica GB Sound Driver Synth — Square Edition

Experimental Tauri desktop app for exploring Game Boy sound drivers.
Start with a built-in Project or provide your own compatible GBS file.
No game files are bundled. Audio uses the same Game Boy WASM and Web Audio engine as the Web app.
The desktop app has its own storage. Use Export Project ZIP and Import Project to transfer work.

## Development

Install Rust stable, Node 22+, Python 3.11+ and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).
The committed frontend works without a separate Web checkout.

```sh
npm ci
npm test
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm run dev
```

- `npm run test:native` opens a hidden temporary WebView on macOS. It checks the export bridge, starter Project, ZIP round trip, Monaco, a synthetic GBS worker request and nonzero pulse samples. It never plays through the speakers.
- Run `npx playwright install chromium webkit` then `npm run test:browser`. Optional FFL1_GBS and FFL3_GBS environment variables point to local test files. The browser tests simulate the OS response to save requests.
- Before release, test physical audio, saving and reopening a ZIP through the OS dialogs, and persistent storage after relaunch on each supported platform.

## Updating the Web bundle

Run `node scripts/package_itch_square_gb_sd.mjs X.Y.Z` in the Web repository. Here, run
`npm run import:release -- /path/to/tetorica-gb-sound-driver-square-synth_X.Y.Z_itch.zip --version X.Y.Z`.
Import replaces dist. Use only a trusted Web build. The importer records original hashes in release.lock.json
and the desktop save adapter in local-changes.json. It aborts if the expected export code changes.
Do not edit dist directly. Update assets/app-icon.png and run `npm run icons` when refreshing the icon.

## Packaging

Run Build Desktop manually or push a v-prefixed tag. The workflow tests the frontend and builds Windows x64 NSIS and Linux x64/arm64 deb and AppImage installers. It only uploads Actions artifacts.

For macOS install both Rust Apple targets and the Developer ID Application certificate.
Set APPLE_SIGNING_IDENTITY, APPLE_TEAM_ID, APPLE_ID and APPLE_PASSWORD in the local signing environment.
For DMG submission, optionally set NOTARY_PROFILE to a notarytool Keychain profile for the same team. Otherwise the script uses the Apple credentials above.
Run `./deploy_mac.sh --notarize-only` to process the two existing signed DMGs for the current version without rebuilding. Stapling updates the files in place. Images with valid tickets skip submission.
Run `./deploy_mac.sh` for Apple Silicon and Intel. Only distribute images after all signature, notarization, stapling and Gatekeeper checks succeed. Never publish debug or unsigned builds.

## Sources and licenses

- [Web application, icon, test suite and Tauri experiment](https://github.com/kyorohiro/hello_ymfm_wasm/tree/ef1e5b89440081d4917d3ab22790ec95b1ac0b27) and [driver research](dist/synth-square-gb-sd/SOURCES.md)
- [DMG desktop project](https://github.com/kyorohiro/tetorica-dmg-synth-tauri/tree/3be4ad1ff15ccb162a6377042e2bd3968cc9cb43) for build, import, native export and tests. See [upstream license](desktop/LICENSE).
- [BSD-3-Clause](LICENSE), [Web notices](dist/synth-square-gb-sd/LICENSES.txt), [Tauri](https://github.com/tauri-apps/tauri) and [dialog plugin](https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/dialog). Dependency versions are pinned in Cargo.lock and package-lock.json.
