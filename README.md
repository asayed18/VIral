![VIral — larp-viral: GTA VI (Xbox Series) running natively on Windows PC](assets/social-preview.png)

# VIral (`larp-viral`)

[![CI](https://github.com/asayed18/larp-viral/actions/workflows/ci.yml/badge.svg)](https://github.com/asayed18/larp-viral/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/asayed18/larp-viral?label=latest%20release)](https://github.com/asayed18/larp-viral/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/asayed18/larp-viral/total)](https://github.com/asayed18/larp-viral/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Windows](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4)](#5-step-quick-start)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange)](#building-from-source)

**Play the Xbox Series build of GTA VI natively on Windows PC.** VIral (`larp-viral`) is a
GPL-3.0-or-later fork of [larp / LarpCity](https://github.com/larpcity/larp) (built on
**VIctory** by Marvisak), a compatibility layer that runs an Xbox Series title
natively on Windows from files the user supplies.

> **⬇ Download the latest release:** [**asayed18/larp-viral — Latest Release**](https://github.com/asayed18/larp-viral/releases/latest)
> — then follow the [5-Step Quick Start](#5-step-quick-start) below.
> **Questions & setup help:** [GitHub Discussions](https://github.com/asayed18/larp-viral/discussions) ·
> **Bugs:** [GitHub Issues](https://github.com/asayed18/larp-viral/issues) (attach `larp zip-logs` output).

**This repository contains no game files, code or assets.** You need your own
copy of the game. It is not affiliated with or endorsed by the game's
developer or publisher.

### VIral highlights

- **DLSS black-screen fix path** (`LARP_UPSCALER=dlss`, Streamline) + FSR upscaling, MFG unlocker for RTX 30-series
- **AMD `amdxc64` crash fixes** (RX 9060 XT / 9070 / 9070 XT) and **one-command NVIDIA shader-heap fix** (`larp nv-profile`)
- **Native DualSense / DualShock 4** (USB + Bluetooth, rumble, adaptive triggers) + **Raw Input mouse & keyboard**, PlayStation/PC button prompts
- **Phone-call voice audio fixed** (`xapu.dll` / `acphal.dll`, XMA2) and **CPU DSP reverb** (`chad.dll`)
- **HDR10 output**, live exposure slider, display-mode/refresh controls, built-in `mods\` DLL/ASI loader
- **7-language UI** (EN, DE, FR, PL, TR, 简体中文, 繁體中文), custom output-resolution fix (1440p/1080p/936p/720p), one-click `larp zip-logs` support packs

Full feature list: [What's Added in VIral](#whats-added-in-viral).

---

## Documentation Hub

| Guide | What It Covers |
|---|---|
| **[Setup, Quick Start & Save Migration](docs/setup-and-quickstart.md)** | Required `Larp\` folder structure, `nv-profile`, VRAM presets (`series-s` vs `series-x`), laptop iGPU fix, save transfers, AmericasLauncher |
| **[Troubleshooting, Exit Codes & Crash Offsets](docs/troubleshooting-and-crashes.md)** | Instant fixes for `-2005270523`, `-1073741819` (AMD), `-1073740791` (`WaterTarget`), `-2147483645` (`+0x3e42541`, `+0x247af2d`, etc.) |
| **[Controls, Mouse & Keyboard, DualSense & Mods](docs/controls-and-input.md)** | Raw Input mouse capture, default PC GTA keys, custom [`controls.example.ini`](docs/controls.example.ini), native DualSense USB/BT, `mods\` loader |
| **[Community FAQ (Q&A)](docs/faq.md)** | Why RAM/FPS is better (UMA), Ray Tracing & resolution defaults, 5–10 min 8 GB crash fix, Profile Inspector `victory.exe` mistake, building from source |
| **[CLI & Environment Variables Reference](docs/environment-variables.md)** | Every `larp.exe` command and `LARP_*` environment switch |

---

## Downloads: VIral vs. Upstream vs. Original Stock

| Version | Branch / Release | Direct Source ZIP |
|---|---|---|
| **VIral — this repo (Recommended)** | [`main`](https://github.com/asayed18/larp-viral/tree/main) / [**Latest Release**](https://github.com/asayed18/larp-viral/releases/latest) | [Download VIral Source (.zip)](https://github.com/asayed18/larp-viral/archive/refs/heads/main.zip) |
| **Upstream larp / LarpCity (parent fork)** | [`main`](https://github.com/larpcity/larp/tree/main) / [LarpCity Releases](https://github.com/larpcity/larp/releases/latest) | [Download LarpCity Source (.zip)](https://github.com/larpcity/larp/archive/refs/heads/main.zip) |
| **Original Stock `larp` (`1c2a608`)** | [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) / [`v1c2a608-stock-original`](https://github.com/larpcity/larp/releases/tag/v1c2a608-stock-original) | [Download Stock Source (.zip)](https://github.com/larpcity/larp/archive/refs/tags/v1c2a608-stock-original.zip) |

---

## 5-Step Quick Start

> **Important:** Do **not** run `larp.exe` in an empty folder! You need the full Larp runtime folder (`configure.cmd`, `series-s.cmd`, `series-x.cmd`, `bin\dlss\`, `bin\fsr\`, `bin\shader-replace\`), then replace **`Larp\bin\larp.exe`** with the binary from the [**latest VIral release**](https://github.com/asayed18/larp-viral/releases/latest).

1. **Extract base Larp package** and replace `Larp\bin\larp.exe` with the latest Enhanced `larp.exe`.
2. **Run `configure.cmd`** and select your unpacked game folder (containing `game_scarlett_master.exe` and `.rpf` files).
3. **NVIDIA GPUs — Set Shader Heap once** (open **Windows PowerShell as Administrator** and paste one line):
   ```powershell
   & "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048
   ```
   *(Use `--mb 1024` for 8 GB VRAM cards; no NVIDIA Profile Inspector needed!)*
4. **Laptops / CPUs with Integrated Graphics:** Go to **Windows Settings > System > Display > Graphics**, add `Larp\bin\larp.exe`, and set it to **High Performance** (your dedicated GPU).
5. **Launch via `series-s.cmd`** (recommended for 8–12 GB VRAM) or **`series-x.cmd`** (16 GB+ VRAM). **Wait for the shader compilation counter at the top of the window to reach 100%** — keyboard, mouse, and controller input are intentionally held until compilation finishes!

---

## Fast Self-Diagnosis (Most Common Issues)

*(Full details and register/offset tables in **[docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md)**.)*

| Symptom / Error | Cause & Fix |
|---|---|
| **`exit -2005270523`** (`0x887A0005` after loading screen) | **GPU Device Removed.** On NVIDIA, run `& "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048` (or `1024`) from **Admin PowerShell**. On 8–12 GB cards, use `series-s.cmd` and set `stream_budget = 2500` in `options.ini`. |
| **`exit -1073741819`** (`0xC0000005` on **AMD RX 9060 XT / 9070 / 9070 XT**) | **AMD `amdxc64` shader compiler crash.** Replace `Larp\bin\larp.exe` with the [**latest VIral release**](https://github.com/asayed18/larp-viral/releases/latest) AND **delete the entire `Larp\cache` folder** before launching so broken cached DXIL is rebuilt. |
| **`exit -1073740791`** (`WaterTarget: no host copy`) | **Wrong GPU or out of VRAM.** Force `Larp\bin\larp.exe` to **High Performance** in Windows Graphics Settings (fixes laptops/iGPUs), launch `series-s.cmd`, and set `stream_budget = 2000` in `options.ini`. |
| **`exit -2147483645`** (`+0x3e42541` in `crashes.log` after title screen) | **Missing texture DB file.** Verify `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes) exists — some repacks omit the `graphics\` subfolder. |
| **`exit -2147483645`** (`+0x247af2d` at `System Init`, Frame 0) | **Custom output resolution assert.** **Fixed in [current VIral builds](https://github.com/asayed18/larp-viral/releases/latest)** (`2560x1440`, `1920x1080`, `1664x936`, `1280x720` now launch cleanly via legacy UI layout + 2 MiB-aligned UI pool sizing). On older builds, delete `resolution = ...` from `settings.ini`. |
| **`Error: no replacement shaders: none of these folders exists`** | You ran `larp.exe` outside the full Larp package. Place `larp.exe` inside **`Larp\bin\`** next to `shader-replace\`, `dlss\`, and `fsr\`, and launch via `series-s.cmd` / `series-x.cmd`. |
| **Keyboard / Mouse / Controller doesn't respond at startup** | Wait for the pipeline compilation bar at the top of the screen to finish! For DualSense/controllers, also **close Steam and DS4Windows** so they don't hijack the controller. |
| **Where is `controls.ini`? / How to transfer Darner saves?** | `controls.ini` is optional — copy [`docs/controls.example.ini`](docs/controls.example.ini) to `Larp\controls.ini` to customize keys. For saves, copy **both** `saves\` and `storage\` into `Larp\data\7952987A\` ([guide](docs/setup-and-quickstart.md#4-migrating-game-saves-darner--victory--foxhound--larp)). |
| **Missing voice audio on phone calls** | **Fixed in [current VIral builds](https://github.com/asayed18/larp-viral/releases/latest)** — ported `DECODE_CONVERT_OPUS` + `CONVERT_PCM` sample-rate conversion (`xapu.dll`) and XMA2 overlap carry/resume (`acphal.dll`). Update `Larp\bin\larp.exe` to the latest release. |

---

## Reporting Bugs (`larp zip-logs`)

If you hit an issue not covered above, generate a sanitized log archive (your **Windows username is automatically stripped**):

```powershell
& "C:\path\to\Larp\bin\larp.exe" zip-logs
```

Attach the generated `Larp\logs\larp-logs-*.zip` along with your GPU, driver version, CPU, RAM, and launcher (`series-s` / `series-x`) in **[GitHub Issues](https://github.com/asayed18/larp-viral/issues)**.

---

## What's Added in VIral

Built on **larp** (Community Enhanced Fork) + **Darner** (`GPL-3.0-or-later`) patches, with additional VIral optimizations:

- **DLSS black-screen fix path** — use `LARP_UPSCALER=dlss` (Streamline) to avoid FSR4 shader-translation failures (`malformed shader: no DXIL part`) that produced black output.
- **`watch.rs` guard micro-optimization** — known-view path skips redundant lock + `views` BTreeSet insert (one mutex acquisition instead of two).
- **Stable baseline settings** — `settings.ini` tuned for GTA VI baseline runs (`resolution = 1920x1080`, `upscaler_mode = performance`) with profiling via `LARP_GPU_TIMING=1`.
- **Phone Call & Voice Audio Fix (`xapu.dll` + `acphal.dll` + XMA2)** — full `DECODE_CONVERT_OPUS` and `CONVERT_PCM` sample-rate/pitch conversion, unaligned output safety, `ApuHeapGetState`, and XMA2 overlap-buffer carry/resume so in-game phone calls play cleanly.
- **Custom Output Resolution Fix (`1440p` / `1080p` / `936p` / `720p`)** — prevents the `System Init` Frame 0 (`+0x247AF2D`) assert when setting custom output resolutions in `settings.ini` or `F10`.

- **7-Language UI Localisation (`--lang` / `LARP_LANGUAGE` / `F10` Language Menu)** — English, Deutsch, Français, Polski, Türkçe, 简体中文, and 繁體中文 with automatic OS language detection and Unicode/CJK overlay rendering (PR #13).
- **Standalone CPU DSP Reverb (`chad.dll`)** — real partitioned frequency-domain FFT convolution for room/tunnel/environment acoustic reverb instead of dry silence (PR #1).
- **Opt-in Stutter-Free Pipeline Wait Budget (`LARP_PIPELINE_WAIT_MS=8`)** — caps per-frame graphics pipeline compilation wait so new shaders while driving don't hitch the render thread (PR #3).
- **Full Mouse & Keyboard Support (`LARP_CONTROLS=auto|mnk|pad`)** — Raw Input (`WM_INPUT`) mouse look, LMB/RMB triggers, MMB/XButton1/XButton2, scroll-wheel cycling, sensitivity/invert options, and custom `controls.ini`.
- **Native DualSense / DualSense Edge / DualShock 4 HID** (USB & Bluetooth) with rumble, lightbar (`LARP_DS_LIGHTBAR=RRGGBB|off`), **adaptive triggers** (`LARP_DS_TRIGGERS=1`), and trigger rumble (`LARP_DS_TRIGGER_RUMBLE=1`).
- **PlayStation & PC Keyboard Button Prompts** (`LARP_PROMPTS=auto|playstation|keys|xbox`).
- **Auto NVIDIA Shader Heap Fix (`larp nv-profile`)** — sets `0x001ABC0F` (`1024` or `2048` MiB) via NVAPI without NVIDIA Profile Inspector.
- **AMD `amdxc64` Crash Fixes** — includes both the DXIL `size_view_handle` non-uniform buffer query fix and automatic skip of `cad3ecfdcdcf2a7d` on AMD GPUs (`LARP_LEAVE_OUT` also supported).
- **MFGUnlocker Support (`LARP_MFG_UNLOCKER=1`)** — unlocks DLSS Frame Gen / Multi-Frame Gen on RTX 30-series GPUs.
- **Built-in `mods\` DLL/ASI Loader + Z-ROX Controller Hold (`LARP_TRAINER=1`)**.
- **Display Mode, Refresh Rate & Dark Title Bar** (`LARP_DISPLAY_MODE=borderless|fullscreen|windowed`, `LARP_DISPLAY_REFRESH=<Hz>`, `LARP_DARK_TITLE=auto|1|0`).
- **Live Exposure / Brightness Slider (`LARP_EXPOSURE` + `F10` Menu)** (`-2.0` to `+2.0` EV live).
- **Native HDR10 Output (`LARP_HDR=1`)** (`DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020`).
- **Startup Hardware & Driver Advisor** + **One-Click Log Packager (`larp zip-logs`)** + **DirectStorage & Preload Thread Tuning** (`LARP_DSTORAGE_WORKERS`, `LARP_DSTORAGE_STAGING_MB`, `LARP_PRELOAD_THREADS`).

---

## Building from Source

Requirements: Windows 10/11 x64, Rust (`1.98+` or latest `stable`), Visual Studio 2022 C++ Build Tools, and Windows 10/11 SDK (`dxc.exe`).

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable'
cargo build --release -p larp
# Then copy target\release\larp.exe into your Larp\bin\ folder!
```

---

## Support, Contributing & Updates

- **Bugs / crashes:** open a [GitHub Issue](https://github.com/asayed18/larp-viral/issues/new/choose) and attach the `Larp\logs\larp-logs-*.zip` from `larp zip-logs` (sanitized) plus your GPU, driver, CPU, RAM, and launcher (`series-s` / `series-x`).
- **Questions & setup help:** [GitHub Discussions](https://github.com/asayed18/larp-viral/discussions) — please check [Troubleshooting](docs/troubleshooting-and-crashes.md) and the [FAQ](docs/faq.md) first.
- **Contributions:** read [CONTRIBUTING.md](CONTRIBUTING.md). Small, focused PRs welcome; never commit game files or prebuilt binaries.
- **Stay updated:** click **Watch** (top of this repo) for release alerts, or **Star** if VIral helped you — it is how other GTA VI PC players find this fork.

---

## Credits & License

- **VIctory** by Marvisak and contributors (`GPL-3.0-or-later`).
- **[Darner](https://github.com/tyr0nsur/Darner)** and contributors (`GPL-3.0-or-later`) for DualSense HID, button prompts, `nv-profile`, HDR10, exposure, AMD `amdxc64` fixes, and Z-ROX controller hold.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (`GPL-2.0-only`) as behavioral reference.
- **[larp / LarpCity](https://github.com/larpcity/larp)** — upstream Community Enhanced Fork (this repo's parent fork): GTA VI Xbox Series → Windows compatibility layer with DLSS/FSR4 upscaling guard fix, `watch.rs` mutex guard optimization, `settings.ini` resolution/upscaler_mode tuning, and performance profiling.
- **This repository (VIral)** — Optimizations and measurements for running GTA VI on Windows via larp.

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).
