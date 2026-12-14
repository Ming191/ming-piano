# Ming Piano

A desktop piano and practice studio built with React, Material Web, Tauri 2 and Rust. Scores are imported from MIDI, MusicXML or EOP, stored in SQLite, and played by the Rust transport. The 61-key view covers C2–C7. Choose key names, note names or both in Settings.

## Develop

Install the Tauri system prerequisites and Node 22. On Debian/Ubuntu the native build needs WebKitGTK, appindicator, librsvg, patchelf and ALSA development packages. From the repository root:

```sh
npm ci
npm run tauri dev
```

Windows uses Raw Input. Other desktop platforms pass keyboard events through the desktop client. The virtual piano plays the pitch clicked, independent of transpose. Physical keys and score playback transpose; the waterfall omits notes outside the visible range. A missing device is not silently replaced. Select Native to use the built-in synthesizer or choose an SF2 in Settings; external MIDI and Pianissimo are separate outputs.

## Verify

```sh
npm run build
npm run lint -- --deny-warnings
npm run test:types
npm test
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

The browser tests use Chrome. For Playwright-managed Chromium, install it with `npx playwright install chromium` and set `PLAYWRIGHT_BUNDLED_CHROMIUM=1`. With an active Windows debug app, isolate test artifacts by adding `--target x86_64-pc-windows-gnu` (or the installed host triple) to Cargo test and clippy. Do not close a running user's app to free a binary.

For a Windows release smoke test, set `MING_PIANO_PROFILE` in the test process to a **fresh absolute directory** outside the normal data directory. This selects a separate SQLite database and skips legacy JSON migration. Invalid paths fail startup. Set `WEBVIEW2_USER_DATA_FOLDER` to a separate fresh absolute directory as well to isolate WebView storage. Neither variable needs a system-wide change.

Offline timing probes (synthetic scores and an original tiny SoundFont, no hardware):

```sh
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture
```

See [engine boundaries and invariants](docs/adr/0001-engine-boundaries.md).

## Release

Use the Build Desktop workflow for Windows: it builds the x86 bridge from the same checkout, copies it to the Tauri resources folder and archives commit, target and SHA-256 metadata. A checked-in bridge binary alone is not evidence of a current build. For a manual release, use a clean checkout, a Windows x86 linker and the same source-build and hash steps as CI before `npm run tauri build`. Linux packages include the score catalog but not the Windows bridge.

Before shipping, install on an isolated Windows profile, launch, import and play a score, exercise physical PrtSc and sustain, unplug/reselect a MIDI port, check SF2 and Pianissimo, then exit and reopen. Confirm the bridge process exits and the installed binary matches its recorded hash. Hardware and installer checks are separate from green software tests.
