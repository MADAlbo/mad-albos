@echo off
setlocal
rem PLAY_HIGH: for GeForce RTX 4060 Ti to RTX 4070 Ti, and RTX 3080 to RTX 3090.
rem DLSS Balanced, hardware ray tracing, no Ray Reconstruction, frame generation 2x, Reflex.
rem RTX 30-series: DLSS frame generation needs an RTX 40 or 50 card. Change
rem LARP_FRAME_GENERATOR below from dlss to fsr.
rem Edit a line below to change it. These values win over the F10 menu for this run.
set "MAD_PRESET=HIGH"
set "MAD_NEEDS_STREAMLINE=1"

rem Upscaler: dlss, fsr, xess or off (the game's own). Upscaler mode, as a part of the screen size:
rem   1 = native (DLAA), 0.77 = ultra quality, 0.667 = quality, 0.58 = balanced,
rem   0.5 = performance, 0.333 = ultra performance.
set "LARP_UPSCALER=dlss"
set "LARP_UPSCALER_SCALE=0.58"
rem Ray tracing: hardware or off. Ray Reconstruction: on or off.
set "LARP_RT=hardware"
set "LARP_RR=off"
rem Frame generation: off, 2x, 3x or 4x. Generator: dlss (RTX 40/50), fsr (any card) or xess.
set "LARP_FRAME_GENERATION=2x"
set "LARP_FRAME_GENERATOR=dlss"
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
