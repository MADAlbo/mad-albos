@echo off
setlocal
rem PLAY_BENCHMARK: fixed settings for comparing results with other players.
rem No frame generation, so the counter shows real frames. DLSS Quality, hardware ray tracing,
rem DLSS Ray Reconstruction, frame-rate cap 60, Reflex. Keep the screen shape the same as
rem the results you compare with.
set "MAD_PRESET=BENCHMARK"
set "MAD_NEEDS_STREAMLINE=1"

rem Upscaler: dlss, fsr, xess or off (the game's own). Upscaler mode, as a part of the screen size:
rem   1 = native (DLAA), 0.77 = ultra quality, 0.667 = quality, 0.58 = balanced,
rem   0.5 = performance, 0.333 = ultra performance.
set "LARP_UPSCALER=dlss"
set "LARP_UPSCALER_SCALE=0.667"
rem Ray tracing: hardware or off. Ray Reconstruction: on or off.
set "LARP_RT=hardware"
set "LARP_RR=on"
rem Frame generation off for real frame rates.
set "LARP_FRAME_GENERATION=off"
set "LARP_FRAME_GENERATOR=dlss"
rem Frame-rate cap: 20, 30, 40 or 60.
set "LARP_FRAME_RATE=60"
rem NVIDIA Reflex: off, on or boost.
set "LARP_REFLEX=on"
rem Shared by every PLAY file: the fps counter top-left (F9 cycles it: simple, full, off),
rem the MAD Albos red and black overlay colours, and two GPU barrier tweaks.
set "LARP_PERF_OVERLAY=simple"
set "LARP_OVERLAY_THEME=preset=ink;accent=e10600;ok=e10600;danger=ff2a2a;warn=b30000;border=3a0000;border-strong=8a0000;surface=140000;surface-hover=2a0000"
set "LARP_MAD_BARRIER_SCOPES=1"
set "LARP_SCOPED_COPY_BARRIER=1"

call "%~dp0_run.cmd"
endlocal
