@echo off
setlocal
rem PLAY_AMD_EXPERIMENTAL: for AMD Radeon RX 6000-series (RDNA 2) and newer. Experimental.
rem FSR Quality, ray tracing off, FSR frame generation 2x. No NVIDIA Reflex.
rem Edit a line below to change it. These values win over the F10 menu for this run.
set "MAD_PRESET=AMD_EXPERIMENTAL"
set "MAD_NEEDS_STREAMLINE=0"

rem Upscaler: dlss, fsr, xess or off (the game's own). Upscaler mode, as a part of the screen size:
rem   1 = native (DLAA), 0.77 = ultra quality, 0.667 = quality, 0.58 = balanced,
rem   0.5 = performance, 0.333 = ultra performance.
set "LARP_UPSCALER=fsr"
set "LARP_UPSCALER_SCALE=0.667"
rem Ray tracing: hardware or off.
set "LARP_RT=off"
set "LARP_RR=off"
rem Frame generation: off or 2x. Generator: fsr (or xess).
set "LARP_FRAME_GENERATION=2x"
set "LARP_FRAME_GENERATOR=fsr"
rem NVIDIA Reflex is for NVIDIA cards only.
set "LARP_REFLEX=off"
rem Shared by every PLAY file: the fps counter top-left (F9 cycles it: simple, full, off),
rem the MAD Albos red and black overlay colours, and two GPU barrier tweaks.
set "LARP_PERF_OVERLAY=simple"
set "LARP_OVERLAY_THEME=preset=ink;accent=e10600;ok=e10600;danger=ff2a2a;warn=b30000;border=3a0000;border-strong=8a0000;surface=140000;surface-hover=2a0000"
set "LARP_MAD_BARRIER_SCOPES=1"
set "LARP_SCOPED_COPY_BARRIER=1"

call "%~dp0_run.cmd"
endlocal
