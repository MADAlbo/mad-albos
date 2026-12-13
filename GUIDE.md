# MAD Albos player guide

This guide gets you from the download to playing. It also explains the presets, screen shapes and frame generation, and what to do when something goes wrong.

You need your own legally dumped copy of the game. MAD Albos does not include any game files.

## Quick start

1. **Download and extract.** Take `MAD-Albos-0.7.0-launcher-win64.zip` (with the launcher) or `MAD-Albos-0.7.0-play-win64.zip` (preset files only). Extract it to a normal folder, for example `D:\MAD-Albos`. Do not put it inside the game folder or in `Program Files`.
2. **Get the runtimes.** Right-click `scripts\get-runtimes.ps1` and choose **Run with PowerShell**. It downloads the files listed under [Runtimes](#runtimes) into the MAD Albos folder. The launcher's **Runtimes** page does the same.
3. **NVIDIA cards: set the driver profile.** Double-click `presets\NVIDIA_PROFILE.cmd` and allow administrator rights. You only do this once (and again if `0x887A0005` crashes come back after a driver update).
4. **Pick your screen shape.** Double-click one `presets\ASPECT_*.cmd` file (see [Screen shape](#screen-shape)). Skip this on a normal 16:9 monitor.
5. **Play.** Double-click one `presets\PLAY_*.cmd` file (see [Which version should I use?](#which-version-should-i-use)). The first time, it asks for your game folder: paste the folder that holds `game_scarlett_master.exe` and press Enter. Or start `mad-albos-launcher.exe` and press **Play**.

The first start takes longer. See [First start](#first-start-shader-compiling).

## Which version should I use?

Each `PLAY_*.cmd` file is a ready-made set of settings. Pick the row that matches your PC.

| Your PC | File | Upscaler | Ray tracing | Frame generation |
|---|---|---|---|---|
| RTX 4080, 4090, RTX 50-series | `PLAY_ULTRA` | DLSS Quality | on, with Ray Reconstruction | 2x DLSS |
| RTX 4060 Ti to 4070 Ti, RTX 3080 to 3090 | `PLAY_HIGH` | DLSS Balanced | on | 2x DLSS (RTX 30: change it to FSR, see below) |
| RTX 2060 to 3070, any 8 GB card | `PLAY_PERFORMANCE` | DLSS Performance | off | 2x FSR |
| Older or weaker CPU (the city stutters, the GPU is not busy) | `PLAY_LOW_CPU` | DLSS Balanced | on | 2x DLSS |
| AMD Radeon RX 6000 (RDNA 2) or newer | `PLAY_AMD_EXPERIMENTAL` | FSR Quality | off | 2x FSR |
| Comparing results with other players | `PLAY_BENCHMARK` | DLSS Quality | on, with Ray Reconstruction | off, capped at 60 fps |
| RTX 50-series, or RTX 40 with the MFG-Unlocker | `PLAY_MFG_3X` | DLSS Quality | on, with Ray Reconstruction | 3x DLSS |

More details:

- `PLAY_PERFORMANCE` also lowers texture detail one level, the draw distance to 90%, and crowds and traffic to 85%.
- `PLAY_LOW_CPU` lowers the draw distance to 80% and crowds and traffic to 65%. That takes work off the CPU in busy streets.
- **RTX 30-series:** DLSS frame generation needs an RTX 40 or 50 card. Open `PLAY_HIGH.cmd` (or `PLAY_LOW_CPU.cmd`) in Notepad and change `set "LARP_FRAME_GENERATOR=dlss"` to `set "LARP_FRAME_GENERATOR=fsr"`.
- **Ray Reconstruction** needs one extra file, `dlss\nvngx_dlssd.dll`. The PLAY files that use it offer to download it. You can also run `.\scripts\get-runtimes.ps1 -Components DLSSRR`.
- Every PLAY file shows a small fps counter in the top-left corner. **F9** switches it to the full panel, then off, then back.

### Changing a preset

Open a PLAY file in Notepad. Each setting has a comment above it with the values it takes. Save, then start it again. You can also copy a file, for example to `PLAY_MINE.cmd`, and change the copy.

A value set in a PLAY file wins over the in-game settings overlay (**F10**) for that run. The overlay then shows the setting as "Fixed by ... in the environment". To change it in the overlay instead, delete its line from the PLAY file.

The PLAY files use the same settings and saves folders as the launcher does with its default folders.

**Shader cache:** the PLAY files keep the shader cache in a `cache` folder beside `mad-albos.exe`, so it lands on the drive you unzipped to. It grows to several GB. The launcher keeps its cache in `%APPDATA%\app.madalbos.launcher\cache` on C: by default: if your C: drive is small, unzip MAD Albos to a bigger drive and use the PLAY files, or create a `mad-albos-portable.txt` file beside `mad-albos.exe` so the launcher keeps everything in that folder too. To make the PLAY files share the launcher's cache, open `presets\_run.cmd` and set `MAD_CACHE_IN_APPDATA=1`.

## Screen shape

Run one `ASPECT_*.cmd` file once. Every PLAY file uses it from then on. Without one, the PLAY files use `ASPECT_16x9_NATIVE`.

| Your monitor | File | Game resolution |
|---|---|---|
| Normal 16:9 (1920x1080, 2560x1440, 3840x2160) | `ASPECT_16x9_NATIVE` | the game's own (ultrawide off) |
| Wider than 16:9, but you want the normal picture | `ASPECT_16x9_ON_ULTRAWIDE` | 2560x1440, centred with black bars |
| 21:9 at 1080p | `ASPECT_21x9_1080` | 2560x1080 |
| 21:9 at 1440p | `ASPECT_21x9_1440` | 3440x1440 |
| 21:9 at 1600p | `ASPECT_21x9_1600` | 3840x1600 |
| 32:9 | `ASPECT_32x9_1440` | 5120x1440 |
| Anything else | `ASPECT_AUTO` | your monitor's own resolution |

The ASPECT files change `res_x`, `res_y` and `auto_res` in `ultrawide\uw-options.ini` beside `mad-albos.exe`. Other lines in that file, such as `hud_scale` or `fov_scale`, stay as you set them.

**Keep `borderless_fullscreen` empty** in `uw-options.ini`. MAD Albos already fits the picture to the monitor. A value there makes the picture flicker white. The ASPECT files keep it empty for you. Leave `scale_to_fit` and `stretch_to_fit` empty too: they switch on the same mode.

The launcher has its own **Ultrawide** switch. It uses the same `uw-options.ini`.

## Frame generation

Frame generation makes extra pictures between the frames the game really renders. Motion looks smoother. The game does not react faster: input still follows the real frames.

The fps counter shows two numbers when frame generation is on. The large number is the frames the game really renders each second. The number in brackets is the frames you see. With 2x, every second picture is generated, so the number in brackets is about twice the large one. Judge how the game *feels* by the large number.

- **RTX 40-series:** DLSS frame generation 2x.
- **RTX 50-series:** DLSS multi frame generation up to 4x (`PLAY_MFG_3X` uses 3x).
- **RTX 40 at 3x or 4x:** only with the MFG-Unlocker, a third-party file that `get-runtimes.ps1` downloads to `mfg\MFGUnlocker.dll`. It is not made by NVIDIA. Only `PLAY_MFG_3X` loads it. If the game crashes with it, use `PLAY_ULTRA`.
- **RTX 20 and 30, AMD, others:** FSR frame generation 2x. It works on any card.

Frame generation works best when the real frame rate is already about 40 or higher. Below that, generated frames show more smearing and the game feels slower to respond.

## First start: shader compiling

**Skip most of the wait:** run `presets\PREPARE_SHADERS.cmd` once before playing and type the preset you use (for example `ULTRA`). It compiles the shaders with that preset's settings while you do something else (10-30 minutes, all CPU cores), and the game does not start. Run it again after a new MAD Albos version or a graphics driver update.

On the first start, MAD Albos translates the game's shaders for your graphics card. While it does, a **red progress bar** shows, and the game hitches and stutters, sometimes for 10-15 minutes on a completely fresh start. This is normal, not frozen. The results are cached, so later starts are much smoother. A driver update or a new MAD Albos version can start the process again.

## Honest performance note

The busy city is limited by the CPU, not the graphics card. Each object the game draws costs CPU time, and a dense street has 12,000 to 15,000 of them per frame.

What we measured on an Intel i9-14900K with an RTX 4080 SUPER:

- Dense city at 21:9 with DLSS at 0.58 scale: about **28 to 31 real fps**.
- Normal areas at 1440p 16:9: about **40 real fps**.

Frame generation smooths this out, so the picture you see runs much faster. A faster graphics card or a lower resolution helps little in the dense city. Lower draw distance, crowd and traffic density (`PLAY_LOW_CPU`) help more.

## Runtimes

`scripts\get-runtimes.ps1` downloads these files into the MAD Albos folder and checks each file's SHA-256 hash (and the publisher's signature where there is one) before keeping it:

| Part | Folder | Source |
|---|---|---|
| Microsoft Direct3D 12 Agility SDK 1.620.2 (required) | `D3D12\` | nuget.org |
| NVIDIA DLSS 310.9.16 | `dlss\` | github.com/NVIDIA/DLSS |
| NVIDIA Streamline 2.14.16 (DLSS frame generation, Reflex) | `streamline\` | github.com/NVIDIA-RTX/Streamline |
| MFG-Unlocker 1.7.3 (third-party, see above) | `mfg\` | github.com/dashdogy/MFG-Unlocker |
| AMD FidelityFX SDK 2.4.0 (FSR) | `fsr\` | github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK |
| Intel XeSS SDK 3.0.2 | `xess\` | github.com/intel/xess |
| SDL3 3.4.20 (controllers) | beside `mad-albos.exe` | github.com/libsdl-org/SDL |

Not downloaded unless you ask: `-Components DLSSRR` (Ray Reconstruction) and `-Components DLSSINT8` (an optional third-party package for RTX 20 and 30 that the launcher can use). Run `.\scripts\get-runtimes.ps1 -Help` for all options.

## Troubleshooting

**The game stops with `0x887A0005`.** The graphics device was lost. On NVIDIA, run `presets\NVIDIA_PROFILE.cmd` and allow administrator rights. Run it again after a driver update. If it still happens, try without frame generation.

**The picture flickers white.** Open `ultrawide\uw-options.ini` beside `mad-albos.exe` and make sure `borderless_fullscreen =` has nothing after the `=`. Run your ASPECT file again to fix it.

**"Missing: D3D12\D3D12Core.dll" or another missing file.** Run `scripts\get-runtimes.ps1`. The PLAY files offer to do it for you.

**The PLAY file asks for the game folder again.** The saved folder no longer holds `game_scarlett_master.exe`. Paste the right folder. To pick a different folder, delete `presets\game_dir.txt`.

**The game crashes with `0xC0000005` while using `PLAY_MFG_3X`.** Use `PLAY_ULTRA`, which does not load the MFG-Unlocker.

**Where are the logs?** Each start from a PLAY file writes a log to the `logs` folder beside `mad-albos.exe`, named after the preset and the time. The 20 newest are kept. The launcher shows its logs under **Console**, **Open Logs Folder**. Include the log when you report a problem.

## Credits

MAD Albos is free software under the GNU GPL v3.0 or later. See [CREDITS.md](CREDITS.md) for the projects it is based on.
