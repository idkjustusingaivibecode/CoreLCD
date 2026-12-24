# CoreLCD

A lightweight, customizable open-source replacement for the stock cooler software of the **Cooler Master MasterLiquid Core LCD 360 (4-inch)** AIO liquid cooler (`VID_38C1&PID_000A`, 480×480 USB LCD).

<p align="center">
  <img src="docs/hardware.png" alt="Cooler Master MasterLiquid Core LCD 360 (4-inch)" width="400" />
  <br />
  <sub><strong>Supported Hardware:</strong> Cooler Master MasterLiquid Core LCD 360 — 4-inch 480×480 USB LCD (<code>VID_38C1&amp;PID_000A</code>) · Windows 10 / 11 (x64)</sub>
</p>

Built natively in Rust, CoreLCD talks directly to the display over **WinUSB** — giving you instant live previews, full layout customization, and minimal CPU/RAM footprint.

![CoreLCD Interface Preview](docs/banner.png)

### Why CoreLCD?
- **100% Editable Modular Canvas & 21 Offline Presets:** Click any of the 21 built-in styles (including concentric rings, bento glass, arc gauges, cyberpunk HUD, sparklines, analog/flip clocks, and thermal radar) to edit every frame and widget right in place with zero layout loss. Drag, 4-corner resize, and freely rotate (`0° / 90° / 180° / 270°` snap), then save your presets with live thumbnails to the **Custom** tab.
- **Flexible Frame Layouts & Shapes:** Arrange widgets inside each frame with **Free / Row / Column / Grid (2–3 columns)** layouts and adjustable spacing, and switch frame shapes between **Rounded / Tech (chamfered) / Circle / None**.
- **Rich Visual Widgets & 25 Vector Icons:** Switch PC metrics between **Value / Bar / Segments / Arc / Sparkline / 3-Ring (with per-ring sensor picker) / Radar** and Clock between **Digital / Analog / Flip**, paired with 25 crisp `tiny-skia` vector icons and **Icon / Icon + Text / Text** label modes.
- **33 Live Sensors + Clock Widget:** Mix & match CPU, NVIDIA GPU (`NVML`), RAM, Disk, Network, Fans, Clock, and real-time Game FPS (`ETW` with **Auto** or 1-click **Pick App**).
- **Custom Image & Animated GIF Backdrops:** Per-screen PNG/JPG/GIF backgrounds running at smooth **`10 FPS`** by default with automatic `10 → 5 → 2 FPS` fallback throttling on weak USB hubs.
- **Mix Auto-Cycle & Hardware Control:** Rotate selected screens automatically (`15s / 30s / 1m / 5m` or custom, Sequential or Shuffle), hardware-only `0° / 90° / 180° / 270°` LCD rotation (preview stays upright), `0–100%` brightness, single-instance protection, and a Windows 11 dark system tray menu.

---

## Download & Quick Start

1. Download and extract **`CoreLCD-v1.0.0-win64.zip`** from [Releases](../../releases).
2. Close the stock cooler software (only one app can hold the WinUSB handle at a time).
3. Double-click **`CoreLCD.exe`** — that's it!

> **Note:** Keep the bundled `lhm/` folder next to `CoreLCD.exe`. CoreLCD launches it automatically in the background solely to read CPU/motherboard temperature and fan RPM sensors; everything else is read directly.

---

## Architecture & Refresh Rate

```text
NVML / LhmReader / ETW FPS  ──▶  tiny-skia 480×480  ──▶  JPEG (<= 45 KB)  ──▶  WinUSB (OUT 0x02 / 0x04)
```

- **Panel vs. USB Cadence:** The LCD panel refreshes internally at **30 Hz**, while frames stream over WinUSB Bulk as compressed JPEGs (`<= 45 KB` adaptive quality cap).
- **Static screens:** `1 FPS` (`1000 ms`) with instant (~50 ms) updates on edits and a `5 s` keepalive.
- **Animated GIFs:** Runs at **`10 FPS`** (`100 ms`) by default. Direct rear motherboard USB is recommended; CoreLCD automatically throttles down (`10 → 5 → 2 FPS`) temporarily if a USB hub errors.

---

## Repository Structure

```text
CoreLCD/
├── assets/   # corelcd.ico, corelcd.png, corelcd-tray-32.png, corelcd.rc
├── docs/     # hardware.png, banner.png
├── src/      # main.rs, cute.rs, config.rs, widgets.rs, render.rs, usb.rs, protocol.rs, sensors.rs, fps.rs, system.rs
├── build.rs  # Embeds icon & UAC manifest via windres
├── Cargo.toml
└── LICENSE   # MIT
```

---

## Build from Source

Requires **Rust** (`x86_64-pc-windows-gnu`, >= 1.87) and **MSYS2 MinGW64** (`windres.exe` in `C:\msys64\mingw64\bin`):

```powershell
$env:PATH = "C:\msys64\mingw64\bin;$env:USERPROFILE\.cargo\bin;" + $env:PATH

cargo build --release
```

Output binary: `target\release\monito.exe` (rename to `CoreLCD.exe` alongside `lhm\`).

**Config & Logs:** `%APPDATA%\LCD-395\` (`config.json`, `backgrounds\`, `lcd395.log`, `lhm-sensors.txt`).

---

## Troubleshooting

| Issue | Cause | Fix |
| :--- | :--- | :--- |
| **USB error `0x80070016`** / frequent drops | Weak USB hub or USB Selective Suspend | Plug directly into a rear motherboard USB port, disable **USB Selective Suspend**, and click the red **Disconnected** pill (or Tray → **Reconnect USB**). |
| **Display not detected (`Present: False`)** | Cooler MCU froze after sleep/brownout | Cold-cycle power: unplug the cooler USB header (or switch PSU off for 10s) and reconnect. |
| **Window doesn't open on launch** | Single-instance already running in Tray | Open **CoreLCD** from the Windows System Tray (or hidden icons). |
| **Device in use by another app** | Stock cooler software is holding WinUSB | Exit the stock cooler software completely and disable its auto-start. |
| **CPU temp / Fan RPM shows `--`** | Missing `lhm\` folder or non-Admin launch | Keep `lhm\` next to `CoreLCD.exe` and run as Administrator. |
| **Rotation / Brightness stuck** | `OUT 0x04` control packet missed on reconnect | Re-select angle or nudge brightness once status shows **Connected**. |

---

## License

MIT License — see [LICENSE](LICENSE).
