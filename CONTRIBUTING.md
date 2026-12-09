# Contributing to VIral (`larp-viral`)

Thanks for helping improve GTA VI (Xbox Series) on Windows PC via the larp
compatibility layer. This repository contains **no game files, code, or assets**
from the game — you need your own copy to run it. It is not affiliated with or
endorsed by the game's developer or publisher.

Licensed under **GPL-3.0-or-later** (see [LICENSE](LICENSE)); by submitting a
contribution you agree to license it under the same terms.

## Building from source

Requirements: Windows 10/11 x64, Rust (latest `stable`), Visual Studio 2022
C++ Build Tools, and the Windows 10/11 SDK (`dxc.exe` is located automatically
from the newest Windows Kits install).

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable'
cargo build --release -p larp
# Copy target\release\larp.exe into your existing Larp\bin\ folder
# (next to dlss\, fsr\, shader-replace\) — never run it in an empty folder.
```

Run the test suite before opening a PR:

```powershell
cargo test --workspace
```

## Pull requests

- Keep PRs small and focused on one fix/feature; explain the symptom and fix.
- **Never commit** game files, extracted assets, or prebuilt binaries
  (`*.exe`, `*.dll`, `*.zip`, shader caches, saves/logs).
- Update the matching guide in [docs/](docs/) when you change flags, exit
  codes, controls, or quick-start steps.
- CI (Windows build + workspace tests) must pass.

## Reporting bugs

Run `larp.exe zip-logs`, then open a
[GitHub Issue](https://github.com/asayed18/larp-viral/issues/new/choose) with
the generated `Larp\logs\larp-logs-*.zip` attached, plus your GPU/driver, CPU,
RAM, and launcher (`series-s.cmd` vs `series-x.cmd`). Setup questions go to
[Discussions](https://github.com/asayed18/larp-viral/discussions).

## Credits

Upstream: [larp / LarpCity](https://github.com/larpcity/larp) (parent fork),
built on **VIctory** by Marvisak. See [README Credits](README.md#credits--license).
