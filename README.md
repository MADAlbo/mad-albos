# MAD Albos

<p align="center"><img src="docs/cover.webp" alt="MAD Albos" width="640"></p>

MAD Albos is a standalone Windows x64 build of the `larp` Xbox Series compatibility layer. It runs the title's own executable natively on your PC, translating its graphics and shader calls to Direct3D 12, with DLSS, FSR and XeSS support and a launcher for setup and settings.

**This repository and its release ZIP contain no game files, game code, game assets, saves, caches or proprietary SDK binaries.** You must supply your own legally dumped copy of the game. The project is not affiliated with the game's developer or publisher.

## Requirements

- Your own legally dumped copy of the Xbox Series title.
- Windows 10 or 11 x64 and an x86-64-v3 CPU (AVX2).
- A Direct3D 12 GPU and driver with Shader Model 6.6, enhanced barriers and Resource Binding Tier 3. NVIDIA GeForce RTX is the tested configuration; AMD Radeon RDNA 2 and newer is experimental.
- Microsoft Direct3D 12 Agility SDK beside `mad-albos.exe` (in a `D3D12` folder).
- For DLSS and DLSS frame generation: the NVIDIA DLSS SDK files (`nvngx_dlss.dll`) and NVIDIA Streamline. FSR and XeSS runtimes are optional.

The launcher's **Runtimes** page downloads and verifies the Agility SDK, DLSS, Streamline and the other optional runtimes from their official sources. From PowerShell you can do the same with:

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,DLSS,Streamline
```

## How to run

1. Extract the release ZIP to a writable folder outside your game directory. Keep `mad-albos-launcher.exe` beside `mad-albos.exe` and the `shader-replace` folder.
2. Start `mad-albos-launcher.exe`, choose your game folder, and install the recommended files under **Runtimes**.
3. Press **Play**.

**New here? Read the [player guide](GUIDE.md).** It covers the quick start, which preset fits your PC, screen shapes, frame generation and troubleshooting.

### Without the launcher: presets

The [`presets`](presets) folder has double-click files that start the game with ready-made settings, in both release ZIPs:

- `PLAY_ULTRA`, `PLAY_HIGH`, `PLAY_PERFORMANCE`, `PLAY_LOW_CPU`, `PLAY_AMD_EXPERIMENTAL`, `PLAY_BENCHMARK` and `PLAY_MFG_3X`: settings for different graphics cards and CPUs. The first one you start asks for your game folder once.
- `ASPECT_*`: the screen shape (16:9, 21:9 at 1080p, 1440p or 1600p, 32:9, or your monitor's own).
- `NVIDIA_PROFILE`: sets NVIDIA's shader heap driver setting for `mad-albos.exe`. Run it once on an NVIDIA card.

See [GUIDE.md](GUIDE.md) for what each one does.

To keep launcher settings beside the executable, create an empty `mad-albos-portable.txt` next to `mad-albos-launcher.exe` before the first launch.

Command line, without the launcher:

```powershell
.\mad-albos.exe run 'D:\Games\Title\game_scarlett_master.exe' --execute --console series-s
```

`.\mad-albos.exe config` prints the active data and cache folders (by default `%LOCALAPPDATA%\larp\data` and `%LOCALAPPDATA%\larp\cache`).

## Settings

Change graphics, upscaling, frame generation, controls and paths in the launcher, or press **F10** in game for the settings overlay. **F9** shows the performance overlay. Settings are saved automatically.

The launcher does not update itself; download new versions manually.

Experimental Linux support (Proton or Wine with vkd3d-proton) is described in [linux/README.md](linux/README.md).

## Licence and credits

MAD Albos is free software under the GNU General Public License v3.0 or later; see [LICENSE](LICENSE). See [CREDITS.md](CREDITS.md) for the projects it is based on, and `third-party/` for bundled third-party licences.
