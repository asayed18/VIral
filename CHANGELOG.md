# Changelog

All notable changes to VIral (`larp-viral`) are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [v0.1.0] - 2026-12-09

First release of VIral as `asayed18/larp-viral` (fork of
[larpcity/larp](https://github.com/larpcity/larp)): Xbox Series GTA VI
compatibility layer for Windows PC, built on VIctory. No game files included.

### Added

- DLSS black-screen fix path (`LARP_UPSCALER=dlss`) avoiding FSR4 shader-translation failures
- Phone-call / voice audio fix (`xapu.dll` OPUS/PCM conversion, `acphal.dll` XMA2 overlap carry)
- Custom output-resolution fix (1440p / 1080p / 936p / 720p `System Init` assert)
- AMD `amdxc64` crash fixes; auto NVIDIA shader-heap fix (`larp nv-profile`)
- Full mouse & keyboard (Raw Input, `controls.ini`), native DualSense/DualShock 4 HID,
  PlayStation/PC button prompts, built-in `mods\` loader
- HDR10 output, live exposure slider, display-mode controls, MFG Unlocker support
- Standalone CPU DSP reverb (`chad.dll`), 7-language UI (`--lang` / `LARP_LANGUAGE`)
- One-click sanitized log packager (`larp zip-logs`), hardware/driver startup advisor
- GitHub CI + tag-triggered Windows release workflow with SHA-256 checksums

See [README](README.md#whats-added-in-viral) for the full feature list and
[Troubleshooting](docs/troubleshooting-and-crashes.md) for known exit codes.
