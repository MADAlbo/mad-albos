@echo off
rem MAD Albos: screen shapes for the PLAY files.
rem   _aspect.cmd choose NAME   remember NAME in presets\aspect.txt (the ASPECT_*.cmd files do this)
rem   _aspect.cmd apply         set up the remembered shape before a start (_run.cmd does this)
rem Each shape sets LARP_ULTRAWIDE, and res_x / res_y / auto_res in ultrawide\uw-options.ini beside
rem mad-albos.exe. borderless_fullscreen in that file is always left empty: a value there makes the
rem picture flicker white, because the game already letterboxes itself.
rem No setlocal on purpose: "apply" hands LARP_ULTRAWIDE and LARP_RESOLUTION to _run.cmd.

set "MAD_A_DIR=%~dp0"
for %%I in ("%~dp0..") do set "MAD_A_ROOT=%%~fI"
set "MAD_A_NAME=%~2"
if /i "%~1"=="apply" set "MAD_A_NAME="
if /i "%~1"=="apply" if exist "%MAD_A_DIR%aspect.txt" set /p MAD_A_NAME=<"%MAD_A_DIR%aspect.txt"
if not defined MAD_A_NAME set "MAD_A_NAME=16x9_NATIVE"
for /f "tokens=* delims= " %%A in ("%MAD_A_NAME%") do set "MAD_A_NAME=%%A"

set "MAD_A_UW="
set "MAD_A_RES="
set "MAD_A_X="
set "MAD_A_Y="
set "MAD_A_AUTO=false"
set "MAD_A_TEXT="

if /i "%MAD_A_NAME%"=="16x9_NATIVE" (
    set "MAD_A_UW=0"
    set "MAD_A_TEXT=16:9 monitor, the game's own 16:9 picture"
)
if /i "%MAD_A_NAME%"=="16x9_ON_ULTRAWIDE" (
    set "MAD_A_UW=0"
    set "MAD_A_RES=2560x1440"
    set "MAD_A_X=2560"
    set "MAD_A_Y=1440"
    set "MAD_A_TEXT=16:9 picture at 2560x1440, centred on a wider monitor with black bars"
)
if /i "%MAD_A_NAME%"=="21x9_1440" (
    set "MAD_A_UW=1"
    set "MAD_A_X=3440"
    set "MAD_A_Y=1440"
    set "MAD_A_TEXT=21:9 ultrawide at 3440x1440"
)
if /i "%MAD_A_NAME%"=="21x9_1080" (
    set "MAD_A_UW=1"
    set "MAD_A_X=2560"
    set "MAD_A_Y=1080"
    set "MAD_A_TEXT=21:9 ultrawide at 2560x1080"
)
if /i "%MAD_A_NAME%"=="21x9_1600" (
    set "MAD_A_UW=1"
    set "MAD_A_X=3840"
    set "MAD_A_Y=1600"
    set "MAD_A_TEXT=21:9 ultrawide at 3840x1600"
)
if /i "%MAD_A_NAME%"=="32x9_1440" (
    set "MAD_A_UW=1"
    set "MAD_A_X=5120"
    set "MAD_A_Y=1440"
    set "MAD_A_TEXT=32:9 super ultrawide at 5120x1440"
)
if /i "%MAD_A_NAME%"=="AUTO" (
    set "MAD_A_UW=1"
    set "MAD_A_AUTO=true"
    set "MAD_A_TEXT=ultrawide patches on, at the monitor's own resolution"
)
if not defined MAD_A_UW goto :unknown

set "MAD_A_ARGS="
if defined MAD_A_X set "MAD_A_ARGS=-ResX %MAD_A_X% -ResY %MAD_A_Y%"
powershell -NoProfile -ExecutionPolicy Bypass -File "%MAD_A_DIR%_uw-ini.ps1" -Ini "%MAD_A_ROOT%\ultrawide\uw-options.ini" -Template "%MAD_A_DIR%uw-options.default.ini" -AutoRes %MAD_A_AUTO% %MAD_A_ARGS%
if errorlevel 1 (
    echo Could not write ultrawide\uw-options.ini beside mad-albos.exe.
    exit /b 1
)

if /i "%~1"=="apply" goto :apply
(echo %MAD_A_NAME%)>"%MAD_A_DIR%aspect.txt"
echo Screen shape saved: %MAD_A_TEXT%.
echo Every PLAY file uses it from now on. Run another ASPECT file to change it.
exit /b 0

:apply
set "LARP_ULTRAWIDE=%MAD_A_UW%"
set "LARP_RESOLUTION="
if defined MAD_A_RES set "LARP_RESOLUTION=%MAD_A_RES%"
set "MAD_ASPECT_TEXT=%MAD_A_TEXT%"
exit /b 0

:unknown
echo Unknown screen shape "%MAD_A_NAME%" in presets\aspect.txt.
echo Run one of the ASPECT_*.cmd files to choose a shape again.
exit /b 1
