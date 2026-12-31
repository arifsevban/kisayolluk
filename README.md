# Kısayolluk

![Rust](https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust&logoColor=white)
![Slint](https://img.shields.io/badge/UI-Slint_1.18-2379F4?style=flat-square)
![Platform](https://img.shields.io/badge/Platform-Windows_10%2F11-0078D4?style=flat-square&logo=windows&logoColor=white)
![ONNX](https://img.shields.io/badge/Inference-tract--onnx-4B5563?style=flat-square)
![License](https://img.shields.io/badge/License-MIT-6B7280?style=flat-square)

A lightweight Windows radial menu utility for quick actions on selected image files in File Explorer or on the Desktop. Built with Rust and Slint using the software renderer to keep idle memory usage low.

---

## Tech Stack

- **Rust** (2021 edition) — core application logic and multithreaded event loop
- **Slint** (`1.18`) — radial menu and settings UI (`software` backend)
- **Win32 API** (`windows` `0.62`) — `WH_MOUSE_LL` hook, global hotkeys, Shell/Explorer COM selection, `CF_DIB` clipboard, monitor bounds, system tray
- **image** (`0.25`) — decoding, encoding, Lanczos3 resizing, rotation, and metadata stripping
- **tract-onnx** (`0.23`) — pure-Rust ONNX inference for `u2netp.onnx` background removal
- **serde / serde_json** — configuration persistence (`%APPDATA%\Kisayolluk\config.json`)
- **winres** — embedded PE version info for Task Manager display

---

## Features

- **Triggers** — open the menu on a selected image using **Middle Click** or **`Ctrl + Alt + Space`** (customizable in Settings).
- **Format Conversion** — convert between `PNG`, `JPG`, `WEBP`, `ICO` (auto-downscaled to max `256×256`), `GIF`, `BMP`, and `TIFF`.
- **Background Removal** — removes backgrounds to `<name>_nobg.png` using `u2netp.onnx` (~4.4 MB). The model is downloaded to `%LOCALAPPDATA%\Kisayolluk\models\` on first use, loaded only for the duration of the operation, and dropped immediately afterward.
- **Resize** — presets for `75%`, `50%`, `25%`, `1080p`, and `720p` using Lanczos3 filtering.
- **Quick Tools** — copy image to clipboard (`CF_DIB`), copy full file path, rotate `90°` clockwise, or strip EXIF/metadata.
- **Settings & Tray** — switch language (`Turkish` / `English`), toggle enabled state, start with Windows, customize shortcuts, set JPEG quality, and choose file collision behavior (`AddSuffix`, `Overwrite`, `Skip`).
- **Multi-monitor & DPI aware** — scales hit-test bounds and clamps the menu inside the active monitor's work area.

---

## Usage

1. Select a single image file in File Explorer or on the Desktop.
2. Press the **Middle Mouse Button** or **`Ctrl + Alt + Space`**.
3. Pick an action from the wheel:
   - **Top (`Convert` / `Dönüştür`)** — choose a target image format.
   - **Right (`Remove BG` / `Arka Plan`)** — generate a transparent `<name>_nobg.png`.
   - **Bottom (`Resize` / `Boyutlandır`)** — choose a resize preset.
   - **Left (`Tools` / `Araçlar`)** — copy image, copy path, rotate `90°`, or strip metadata.
4. Click outside the menu, press `Esc`, or trigger the shortcut again to close.

Outputs are saved next to the source file (unless `default_output_dir` is set in `config.json`). Language can be switched anytime from the tray icon → **Settings...** → **Language** (`Türkçe` / `English`).

---

## Download

Grab the latest `kisayolluk.exe` (or `kisayolluk-windows-x64.zip`) from the [Releases](https://github.com/arifsevban/kisayolluk/releases) page and run it directly — no installer required. The icon appears in the Windows system tray (bottom-right overflow menu `^`).

---

## Build

Requires Windows 10/11 (64-bit) and a stable Rust toolchain (`https://rustup.rs`).

```powershell
cargo build --release
```

The binary is written to `target\release\kisayolluk.exe`.

---

## Tests

```powershell
cargo test
```

The `test_bg_remover_inference` test runs automatically if `u2netp.onnx` is already cached locally; otherwise it skips without downloading.

---

## License

[MIT](LICENSE) — Arif S.
