<p align="center">
  <img src="assets/icon.png" alt="Kısayolluk icon" width="76" height="76" />
</p>

<h1 align="center">Kısayolluk</h1>

<p align="center">
  Lightweight Windows radial menu utility for quick actions on selected image files.
</p>

<p align="center">
  <a href="https://github.com/arifsevban/kisayolluk/releases"><img src="https://img.shields.io/github/v/release/arifsevban/kisayolluk?style=flat-square&color=C2414B" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Rust-2021-1A1B20?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Slint-1.18-2379F4?style=flat-square" alt="Slint" />
  <img src="https://img.shields.io/badge/Windows-10%2F11-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/tract--onnx-0.23-4B5563?style=flat-square" alt="tract-onnx" />
  <img src="https://img.shields.io/badge/License-MIT-6B7280?style=flat-square" alt="MIT License" />
</p>

---

Kısayolluk runs quietly in the Windows system tray and opens a minimal radial menu over selected image files in File Explorer or on the Desktop. It uses Slint's software renderer so idle memory usage stays low.

<p align="center">
  <img src="assets/radial_menu.png" alt="Kısayolluk radial menu" width="360" />
</p>

## Download

Get the latest `kisayolluk.exe` or `kisayolluk-windows-x64.zip` from [Releases](https://github.com/arifsevban/kisayolluk/releases) and run it directly — no installer required. Once started, its icon appears in the Windows system tray (bottom-right `^` overflow menu).

## Features

- **Triggers** — open or close the menu on a selected image with **Middle Click** or **`Ctrl + Alt + Space`** (customizable in Settings).
- **Format Conversion** — convert between `PNG`, `JPG`, `WEBP`, `ICO` (auto-scaled to max `256×256`), `GIF`, `BMP`, and `TIFF`.
- **Background Removal** — outputs `<name>_nobg.png` using `u2netp.onnx` (~4.4 MB). The model downloads lazily to `%LOCALAPPDATA%\Kisayolluk\models\` on first use, runs in a background thread, and is dropped immediately after inference.
- **Resize** — presets for `75%`, `50%`, `25%`, `1080p`, and `720p` using Lanczos3 filtering.
- **Quick Tools** — copy image to clipboard (`CF_DIB`), copy file path, rotate `90°` clockwise, or strip EXIF/metadata.
- **Languages** — switch live between **English** and **Turkish** from the tray icon → **Settings...** → **Language**.
- **System Tray & Settings** — embedded app icon with `TaskbarCreated` recovery, start with Windows, custom shortcuts, JPEG quality, and collision strategy (`Suffix`, `Overwrite`, `Skip`).
- **DPI & Multi-Monitor** — scales hit-test bounds properly and clamps the menu inside the active monitor's work area.

## Usage

1. Select a single image file in File Explorer or on the Desktop.
2. Press the **Middle Mouse Button** or **`Ctrl + Alt + Space`**.
3. Pick an action:
   - **Top (`Convert` / `Dönüştür`)** — target image format.
   - **Right (`Remove BG` / `Arka Plan`)** — transparent `<name>_nobg.png`.
   - **Bottom (`Resize` / `Boyutlandır`)** — scale preset.
   - **Left (`Tools` / `Araçlar`)** — copy image, copy path, rotate `90°`, or strip metadata.
4. Click outside, press `Esc`, or trigger the shortcut again to close.

Output files are saved beside the source file unless `default_output_dir` is set in `%APPDATA%\Kisayolluk\config.json`.

## Tech Stack

- **Rust** (2021 edition) — core logic and multithreaded event handling
- **Slint** (`1.18`) — radial menu and settings UI (`software` backend)
- **Win32 API** (`windows` `0.62`) — `WH_MOUSE_LL` hook, global hotkeys, Shell COM selection, `CF_DIB` clipboard, monitor bounds, system tray
- **image** (`0.25`) — decoding, encoding, resizing, rotation, metadata stripping
- **tract-onnx** (`0.23`) — pure-Rust ONNX inference for `u2netp.onnx`
- **serde / serde_json** — JSON configuration persistence
- **winres** — embedded PE version metadata and application icon

## Build from Source

Requires Windows 10/11 (64-bit) and a stable Rust toolchain ([rustup.rs](https://rustup.rs)).

```powershell
cargo build --release
```

Output binary: `target\release\kisayolluk.exe`.

## Tests

```powershell
cargo test
```

`test_bg_remover_inference` runs only when `u2netp.onnx` is already cached locally and skips without downloading otherwise.

## License

[MIT](LICENSE) — Arif S.
