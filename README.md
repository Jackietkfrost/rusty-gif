# Rusty GIF

A small native Win32 screen recorder written in Rust. Move and resize the window over the area you want to capture, then record it as an animated GIF.

Capture only runs while recording or when grabbing a single frame.

## Build

Install a Rust toolchain, then from the project directory:

```powershell
cargo build --release
```

The executable is written to:

```text
target\release\rusty-gif.exe
```

## Run

```powershell
cargo run --release
```

Or launch the built executable directly:

```powershell
.\target\release\rusty-gif.exe
```

## Test

```powershell
cargo test
```

## Features

- Native Win32 window and controls
- Record / Stop at 10, 16, or 33 FPS
- Record dropdown:
  - New (`Ctrl+N`)
  - Open (`Ctrl+O`)
  - 10 FPS (`F1`), 16 FPS (`F2`), 33 FPS (`F3`)
  - Draw Selection (`Ctrl+D`)
  - Capture Cursor (`Ctrl+C`)
  - Full Screen (`Ctrl+F`)
- Frame capture
- Separate frame-editor window with horizontal scrolling
- Right-click frame deletion options
- Green-screen overlay and still-area percentage per frame
- GIF save formats: Quantize, 256 colors, 20 colors, Grayscale, Monochrome
- Saved GIFs use a unique timestamped name such as `GIF_2026-12-13_0905.gif`
- Always-on-top window
