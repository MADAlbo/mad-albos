# Notes for AI assistants (Claude, Codex, Copilot and others)

You are probably helping a player set up, build or troubleshoot MAD Albos. Read this first.

## What this is

MAD Albos runs the player's own Xbox Series copy of the game natively on Windows. `mad-albos.exe` maps the title's executable, translates its D3D12.X calls to host D3D12 and its GPU shaders to DXIL. Nothing from the game is in this repository or the release zips, and nothing from the game may ever be added: no game files, executable bytes, shader dumps, saves, caches or screenshots. Do not commit, upload or paste any of them.

## Running it (most players)

Use a release zip, not a source build. Player guide: `GUIDE.md`. Order:

1. `scripts\get-runtimes.ps1` (downloads the Agility SDK, DLSS, Streamline, FSR, XeSS, SDL3 with hash checks; add `-Components DLSSRR` for Ray Reconstruction). Run it from PowerShell as `& .\scripts\get-runtimes.ps1 -Components D3D12,DLSS,DLSSRR,Streamline,FSR,XeSS,SDL3`; passing the list through `powershell -File` turns it into one string and fails validation.
2. NVIDIA only: `presets\NVIDIA_PROFILE.cmd` once (admin prompt). Without it, `0x887A0005` device-removed crashes can happen.
3. One `presets\ASPECT_*.cmd` for the monitor shape. Never set `borderless_fullscreen` in `ultrawide\uw-options.ini`: the exe letterboxes itself and the two fight (white flicker).
4. One `presets\PLAY_*.cmd` (or the launcher). `GUIDE.md` has the table of which preset suits which GPU and CPU.

## Compile the shaders before playing (saves the long first start)

The first start in the game translates every shader and waits at a red "Compiling pipelines" bar, often 10-15 minutes on a cold cache. Do this ahead of time instead:

- Easiest: `presets\PREPARE_SHADERS.cmd`, then type the preset name the player uses (for example `ULTRA`). It runs `mad-albos.exe prepare-shaders --prepare-mode balanced "<game folder>"` with exactly that preset's settings, so the cache matches what the game asks for.
- By hand: set the same environment as the PLAY file (every `LARP_*` setting feeds the shader cache key; a mismatch means the game translates again) and the same `LARP_CACHE_DIR`, then run `mad-albos.exe prepare-shaders --prepare-mode balanced "<game folder>"`. `--prepare-mode fast` only translates; `full` also builds a host pipeline for every shader (slowest, most complete). `--jobs N` limits threads.
- The PLAY files keep the cache in `cache\` beside `mad-albos.exe` (several GB). A new MAD Albos version, a graphics driver update or a changed setting starts it again.
- Do not run it while the game is running.

## Building from source

- Windows x64, Rust from `rust-toolchain.toml` (rustup installs it), `cargo build --release --locked -p larp` gives `target\release\mad-albos.exe`. Use `--locked` and never change `Cargo.lock` casually: it is hashed into the shader cache key, so churning it invalidates everyone's cache.
- Release builds as published: `RUSTFLAGS=-C target-cpu=x86-64-v3`, `CARGO_PROFILE_RELEASE_LTO=fat`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`. The CPU must support AVX2 (x86-64-v3).
- Packaging: `scripts\build-release.ps1` (needs DXC from the Windows SDK and pnpm or corepack for the launcher).
- Do not run `cargo fmt` on this tree: it is not rustfmt-clean and a format pass would rewrite thousands of unrelated lines.
- Tests: `cargo test --locked -p larp-gpu -p larp-shader`. They need no game data.

## Reading logs

- PLAY files write `logs\<PRESET>-<date>.log` beside `mad-albos.exe`. The first lines list every `LARP_*` setting used.
- `larp_gpu::host: NN fps, NN ms/frame ... NNNN draws/frame` every 5 s: real (pre-frame-generation) frame rate and the scene's draw count. Above about 10,000 draws per frame the game is CPU-bound on per-draw cost; that is normal for the dense city on every build.
- `hitch: frame interval exceeded dt_ms=...`: single long frames. Many in the first minutes of a cold cache are expected.
- `ERROR` lines, `panicked`, or an exit code are what to look at for crashes.

## Things not to do

- Do not add or commit anything from the game, or any downloaded SDK binary.
- Do not disable the asset rules to "make a test pass".
- Do not edit the player's save folder (`LARP_DATA_DIR`); back it up first if a task touches it.
- Do not promise frame rates. Performance depends heavily on CPU in dense areas.
