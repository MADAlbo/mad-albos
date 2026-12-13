@echo off
setlocal
rem PLAY_LOW_CPU: for older or weaker CPUs, where the dense city holds the frame rate back.
rem DLSS Balanced, hardware ray tracing, draw distance 80%%, crowds and traffic 65%%,
rem frame generation 2x, Reflex.
rem Edit a line below to change it. These values win over the F10 menu for this run.
set "MAD_PRESET=LOW_CPU"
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
rem On an RTX 20 or 30 card change dlss to fsr.
set "LARP_FRAME_GENERATION=2x"
set "LARP_FRAME_GENERATOR=dlss"
rem Draw distance: 20%% to 150%% in steps of 10 (125%% and 150%% above 100).
rem Crowd and traffic density: 0%%, 10%%, 25%%, 40%%, 50%%, 65%%, 75%%, 85%%, 100%%, 125%%, 150%%.
set "LARP_DRAW_SCALE=80%%"
set "LARP_CROWD_DENSITY=65%%"
set "LARP_TRAFFIC_DENSITY=65%%"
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
