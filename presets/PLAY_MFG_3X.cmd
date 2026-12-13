@echo off
setlocal
rem PLAY_MFG_3X: DLSS multi frame generation 3x, two generated frames for every real one.
rem RTX 50-series cards do this on their own. RTX 40-series cards only do 2x unless the
rem third-party MFG-Unlocker (mfg\MFGUnlocker.dll, dashdogy/MFG-Unlocker on GitHub, which
rem get-runtimes.ps1 downloads) is loaded; this file loads it when it is there. It is not
rem made by NVIDIA. If the game crashes with it, use PLAY_ULTRA instead.
rem Otherwise the same as PLAY_ULTRA: DLSS Quality, hardware ray tracing, Ray Reconstruction.
set "MAD_PRESET=MFG_3X"
set "MAD_NEEDS_STREAMLINE=1"
set "MAD_USE_MFG=1"

rem Upscaler: dlss, fsr, xess or off (the game's own). Upscaler mode, as a part of the screen size:
rem   1 = native (DLAA), 0.77 = ultra quality, 0.667 = quality, 0.58 = balanced,
rem   0.5 = performance, 0.333 = ultra performance.
set "LARP_UPSCALER=dlss"
set "LARP_UPSCALER_SCALE=0.667"
rem Ray tracing: hardware or off. Ray Reconstruction: on or off.
set "LARP_RT=hardware"
set "LARP_RR=on"
rem Frame generation: off, 2x, 3x or 4x (4x: RTX 50 only).
set "LARP_FRAME_GENERATION=3x"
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
