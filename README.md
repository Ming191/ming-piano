# Ming Piano

Cross-platform Material 3 Piano & Practice Studio built with **React + TypeScript + `@material/web` + Tauri v2 (Rust)**.

## Features
- **Material 3 UI** with Light/Dark theme, `@material/web` components, and persistent settings (`localStorage`).
- **60fps Canvas Waterfall** with translucent glass note bars and progressive illumination synced to a 61-key interactive piano (`C2–C7`).
- **ANSI TKL 87 & Full 104 Keyboard Views** with Left/Right-hand color coding and 0ms Win32 `WH_KEYBOARD_LL` support for `PrtSc / ScrLk / Pause` on Windows.
- **Audio & MIDI Out**:
  - Built-in **Steinway Grand Piano** (`smplr` WebAudio) with always-on Sustain + per-measure re-pedal.
  - Cross-platform native **MIDI Out** (`midir` in Rust) for routing to `loopMIDI` / `PianissimoHost` (Windows) or `ALSA` / `JACK` (Linux).
- **Lead-Sheet Measure & Lyrics Panel** with chord badges, editable per-measure lyrics, and click-to-jump playback.

## Development

```bash
npm install
npm run tauri dev
```

## Build Desktop Binary (Windows & Linux)

```bash
npm run tauri build
```

On **Linux (Debian/Ubuntu)**, install Tauri + ALSA system dependencies first:
```bash
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libasound2-dev
```
