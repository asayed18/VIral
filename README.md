![VIral — larp-viral: GTA VI (Xbox Series) running natively on Windows PC](assets/social-preview.png)

# VIral (`larp-viral`)

[![CI](https://github.com/asayed18/larp-viral/actions/workflows/ci.yml/badge.svg)](https://github.com/asayed18/larp-viral/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/asayed18/larp-viral?label=latest%20release)](https://github.com/asayed18/larp-viral/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/asayed18/larp-viral/total)](https://github.com/asayed18/larp-viral/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Windows](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4)](#5-step-quick-start)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange)](#building-from-source)

**GTA VI (Xbox Series build), running natively on Windows PC.**
You bring your own game files — VIral is the layer that runs them on PC.
One download, no emulator setup circus.

> **⬇ Download the latest release:** [**asayed18/larp-viral — Latest Release**](https://github.com/asayed18/larp-viral/releases/latest)
> — then follow the [5-Step Quick Start](#5-step-quick-start) below.
> **Questions & setup help:** [GitHub Discussions](https://github.com/asayed18/larp-viral/discussions) ·
> **Bugs:** [GitHub Issues](https://github.com/asayed18/larp-viral/issues) (attach `larp zip-logs` output).

**This repository contains no game files, code or assets.** You need your own
copy of the game. It is not affiliated with or endorsed by the game's
developer or publisher.

VIral is a GPL-3.0-or-later fork of [larp / LarpCity](https://github.com/larpcity/larp),
built on **VIctory** by Marvisak.

*How it works, in one line:* it's an Xbox **GDK compatibility layer** for the
**Scarlett (Xbox Series)** build — it implements the console's
`xgameruntime.dll` and `d3d12_xs.dll` APIs, translates console shaders to
DirectX 12, and loads the `.rpf` archives from your own copy of the game.

---

## Performance: original larp vs. VIral

**Short version:** VIral doesn't magically unlock extra FPS. It removes the
hitches, crashes, and wasted CPU/GPU work that make the original feel slower
than your hardware should. On a small-VRAM or AMD card, that difference is
the difference between *"crashes after 10 minutes"* and *just playing*.

| What you feel | Original larp | VIral |
|---|---|---|
| **Driving into new areas** | Hitch/stutter whenever new shaders compile mid-drive | Shader work is spread out (8 ms cap per frame, on by default) — driving stays smooth |
| **First launch, GPU under 10 GB VRAM** | Generic settings; easy to run out of VRAM and crash minutes in | Starts with sensible 1080p/performance settings, and automatically lowers texture streaming to fit your VRAM |
| **AMD RX 9060 XT / 9070 / 9070 XT** | Crashes on load (driver bug) | Fixed — update, delete the old `cache` folder once, play |
| **NVIDIA crash after the loading screen** | You have to hand-configure NVIDIA Profile Inspector (and it's easy to point it at the wrong `.exe`) | One command sets it up for you: `larp nv-profile` |
| **Picture with DLSS on** | Can end up black | DLSS path fixed |
| **Occasional long freeze** | The card can hang on stale data for ~120 frames | Stale data is refreshed within ~4 frames — the long hang is gone |
| **Everyday smoothness** | Time wasted re-checking, re-locking, and re-polling things between frames | That wasted per-frame work is cut down, freeing CPU for the game |

**Same in both (the shared larp design):** ~10 GB typical RAM usage instead of
holding every compiled shader in memory (saves ~11.7 GB vs. keeping all of
them resident), hardware ray tracing on automatically where supported, and
upscaling — `series-s` shows a 1080p picture built from a lower internal
resolution (540p performance / 720p quality), which is the main reason FPS is
higher than a native render would be.

> ⚠️ **Honest FPS note:** anyone promising "+40% FPS" is guessing — your gain
> depends on your GPU, VRAM, and settings. What VIral guarantees is fewer
> hitches and crashes for the same hardware. Don't take our word for it:

### Measure it yourself (2 minutes)

1. Pick a short loop (spawn → drive across town → turn around) and note your
   average FPS with any overlay (Steam, RTSS, etc.), using `series-s` on both builds.
2. Swap only `Larp\bin\larp.exe` between original and VIral. Keep everything else identical.
3. Run the same loop again. Compare average FPS **and** how often it hitches.
4. Post your result in [Discussions](https://github.com/asayed18/larp-viral/discussions)
   with GPU + driver + VRAM — real numbers help the next player with your card.

---

## 5-Step Quick Start

> **Important:** Do **not** run `larp.exe` in an empty folder! You need the
> full Larp runtime folder (`configure.cmd`, `series-s.cmd`, `series-x.cmd`,
> `bin\dlss\`, `bin\fsr\`, `bin\shader-replace\`), then replace
> **`Larp\bin\larp.exe`** with the binary from the
> [**latest VIral release**](https://github.com/asayed18/larp-viral/releases/latest).

1. **Extract the base Larp package** and replace `Larp\bin\larp.exe` with the latest VIral `larp.exe`.
2. **Run `configure.cmd`** and select your unpacked game folder (containing `game_scarlett_master.exe` and `.rpf` files).
3. **NVIDIA only — run this once** (PowerShell as Administrator, paste one line):
   ```powershell
   & "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048
   ```
   *(Use `--mb 1024` for 8 GB VRAM cards. No NVIDIA Profile Inspector needed!)*
4. **Laptop?** In Windows Settings → Display → Graphics, set `larp.exe` to **High Performance** (your real GPU, not the integrated one).
5. **Play:** launch `series-s.cmd` (8–12 GB VRAM) or `series-x.cmd` (16 GB+).
   **Wait until the counter at the top hits 100%** — controls deliberately don't respond until first-time shader compiling finishes.

---

## Stuck? Common problems & fixes

*(Full details in [docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md).)*

| Problem | Fix |
|---|---|
| **Closes with `exit -2005270523`** after loading (NVIDIA) | Run the `nv-profile` command from step 3 above. On 8–12 GB cards use `series-s.cmd` and set `stream_budget = 2500` in `options.ini`. |
| **Closes with `exit -1073741819`** on AMD RX 9060/9070 | Update to the [latest VIral release](https://github.com/asayed18/larp-viral/releases/latest) and **delete the whole `Larp\cache` folder** once, so broken cached files rebuild. |
| **Closes with `exit -1073740791`** ("no host copy") | Usually the wrong GPU or out of VRAM: set `larp.exe` to High Performance in Windows Graphics settings, use `series-s.cmd`, set `stream_budget = 2000`. |
| **Closes with `exit -2147483645`** at the title screen | A texture file is missing: check `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf` exists (some repacks omit the `graphics\` folder). |
| **Closes with `exit -2147483645`** at startup after changing resolution | Fixed in current VIral builds — update. On old builds, delete the `resolution = ...` line from `settings.ini`. |
| **"No replacement shaders" error** | `larp.exe` is in the wrong place. It must sit in `Larp\bin\` next to `shader-replace\`, and be launched via `series-x.cmd` / `series-s.cmd`. |
| **Keyboard / mouse / controller dead at startup** | Wait for the compiling counter to reach 100% first. Still dead? Close Steam and DS4Windows — they hijack controllers. |
| **No voices on phone calls** | Fixed in current VIral builds — just update `Larp\bin\larp.exe`. |
| **Where's `controls.ini`? Moving saves?** | `controls.ini` is optional (copy [`docs/controls.example.ini`](docs/controls.example.ini) to `Larp\controls.ini` to remap keys). Saves: copy **both** `saves\` and `storage\` into `Larp\data\7952987A\` — [guide](docs/setup-and-quickstart.md#4-migrating-game-saves-darner--victory--foxhound--larp). |

Still stuck? Run this, then attach the zip it creates to a
[GitHub Issue](https://github.com/asayed18/larp-viral/issues)
( your username is stripped automatically ):

```powershell
& "C:\path\to\Larp\bin\larp.exe" zip-logs
```

---

## What's Added in VIral

VIral bundles the upstream larp + Darner improvements and adds its own
performance work on top — all in one download:

**Plays smoother**
- Driving into new areas no longer hitches while shaders compile (spread-out shader work, on by default)
- First run starts at 1080p/performance, and cards under 10 GB VRAM automatically stream fewer textures instead of crashing
- Long freezes from stale graphics data are bounded to a few frames instead of ~120
- Less wasted CPU work between frames (fewer redundant checks, locks, and polls)

**Plays on more PCs**
- AMD RX 9060 XT / 9070 / 9070 XT load crash fixed
- NVIDIA owners: no more Profile Inspector setup — one command (`larp nv-profile`)
- DLSS without the black screen; FSR also supported; frame-gen unlock for RTX 30-series

**Plays nicer**
- Phone-call voices work, with proper room/tunnel echo effects
- Mouse & keyboard, DualSense/DualShock 4 (USB + Bluetooth, rumble, adaptive triggers), PlayStation or PC button prompts
- HDR10, brightness slider, borderless/fullscreen options, custom resolutions (1440p/1080p/936p/720p)
- Mods folder (`mods\`) for DLL/ASI mods, 7-language UI (EN, DE, FR, PL, TR, 中文)

Every option and switch is listed in [docs/environment-variables.md](docs/environment-variables.md).

---

## Guides

| Guide | In plain words |
|---|---|
| [Setup & saves](docs/setup-and-quickstart.md) | Folder layout, moving saves, laptop fix |
| [Troubleshooting](docs/troubleshooting-and-crashes.md) | Every crash code and its fix, in one page |
| [Controls](docs/controls-and-input.md) | Mouse, keyboard, DualSense, and remapping keys |
| [FAQ](docs/faq.md) | Why RAM/FPS is better, 8 GB crash fix, common mistakes |
| [Every setting & switch](docs/environment-variables.md) | Reference table, kept out of this page on purpose |

---

## Downloads: VIral vs. upstream vs. original

| Version | Get it |
|---|---|
| **VIral — this repo (recommended)** | [Latest release](https://github.com/asayed18/larp-viral/releases/latest) · [Source (.zip)](https://github.com/asayed18/larp-viral/archive/refs/heads/main.zip) |
| Upstream larp / LarpCity (parent) | [Releases](https://github.com/larpcity/larp/releases/latest) · [Source](https://github.com/larpcity/larp/tree/main) |
| Original stock larp (`1c2a608`) | [Branch](https://github.com/larpcity/larp/tree/stock-original) · [Source (.zip)](https://github.com/larpcity/larp/archive/refs/tags/v1c2a608-stock-original.zip) |

---

## Building from Source

Windows 10/11, Rust (latest stable), Visual Studio 2022 C++ Build Tools, Windows SDK:

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable'
cargo build --release -p larp
# Copy target\release\larp.exe into your Larp\bin\ folder
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the contributor version.

---

## Support, Contributing & Updates

- **Bugs / crashes:** [GitHub Issues](https://github.com/asayed18/larp-viral/issues/new/choose) — attach the `zip-logs` archive above, plus GPU/driver, CPU, RAM, and `series-s` vs `series-x`.
- **Questions:** [GitHub Discussions](https://github.com/asayed18/larp-viral/discussions) — check the guides above first.
- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md). Never commit game files or prebuilt binaries.
- **Stay updated:** **Watch** for release alerts, or **Star** if this helped you play — that's how the next player finds it.

---

## Credits & License

- **VIctory** by Marvisak and contributors (`GPL-3.0-or-later`) — the foundation.
- **[larp / LarpCity](https://github.com/larpcity/larp)** — upstream enhanced fork (this repo's parent).
- **[Darner](https://github.com/tyr0nsur/Darner)** and contributors (`GPL-3.0-or-later`) — DualSense, button prompts, HDR, AMD fixes, and more.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (`GPL-2.0-only`) — behavioral reference.
- **VIral** — performance work and measurements for running GTA VI on Windows via larp.

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).
