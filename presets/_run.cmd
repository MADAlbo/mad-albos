@echo off
rem MAD Albos: the shared runner behind every PLAY_*.cmd file. Start a PLAY file, not this one.
rem It asks once for the game folder (kept in presets\game_dir.txt), checks the runtimes beside
rem mad-albos.exe, applies the screen shape chosen with an ASPECT_*.cmd file, sets the same paths
rem the launcher sets, writes a log to logs\ beside mad-albos.exe and starts the game.
rem The LARP_* values a PLAY file sets win over the F10 menu and settings.ini for that run.

set "MAD_DIR=%~dp0"
for %%I in ("%~dp0..") do set "MAD_ROOT=%%~fI"
set "MAD_EXE=%MAD_ROOT%\mad-albos.exe"
if not defined MAD_PRESET set "MAD_PRESET=CUSTOM"
rem The console the game sees: series-x or series-s.
if not defined MAD_CONSOLE set "MAD_CONSOLE=series-x"
title MAD Albos - %MAD_PRESET%
echo.
echo MAD Albos - %MAD_PRESET%
echo.

if exist "%MAD_EXE%" goto :exe_ok
echo mad-albos.exe was not found at "%MAD_EXE%".
echo Keep the presets folder inside the folder you extracted the zip to.
goto :fail
:exe_ok
if exist "%MAD_ROOT%\shader-replace\" goto :shaders_ok
echo The shader-replace folder is missing beside mad-albos.exe.
echo Extract the whole zip into one folder, not only the .exe files.
goto :fail
:shaders_ok

rem ---- Game folder ---------------------------------------------------------
set "MAD_GAME="
if exist "%MAD_DIR%game_dir.txt" set /p MAD_GAME=<"%MAD_DIR%game_dir.txt"
set "MAD_ASKED="
:game
if defined MAD_GAME if exist "%MAD_GAME%\game_scarlett_master.exe" goto :game_ok
if defined MAD_GAME echo The folder "%MAD_GAME%" has no game_scarlett_master.exe.
echo Where is the game? Paste the folder that holds game_scarlett_master.exe
echo (for example D:\Games\Title) and press Enter.
set "MAD_GAME="
set /p "MAD_GAME=Game folder: "
set "MAD_ASKED=%MAD_ASKED%x"
if "%MAD_ASKED%"=="xxxxx" goto :fail
if not defined MAD_GAME goto :game
set "MAD_GAME=%MAD_GAME:"=%"
for %%I in ("%MAD_GAME%") do if /i "%%~nxI"=="game_scarlett_master.exe" set "MAD_GAME=%%~dpI"
if "%MAD_GAME:~-1%"=="\" set "MAD_GAME=%MAD_GAME:~0,-1%"
if exist "%MAD_GAME%\game_scarlett_master.exe" goto :game_save
echo That folder has no game_scarlett_master.exe. Try again.
echo.
set "MAD_GAME="
goto :game
:game_save
setlocal EnableDelayedExpansion
(echo(!MAD_GAME!)>"!MAD_DIR!game_dir.txt"
endlocal
echo Saved. To pick another folder later, delete presets\game_dir.txt.
echo.
:game_ok

rem ---- Runtimes (scripts\get-runtimes.ps1 puts them beside mad-albos.exe) ---
set "MAD_TRIED="
:runtimes
set "MAD_NEED="
if not exist "%MAD_ROOT%\D3D12\D3D12Core.dll" set "MAD_NEED=1" & echo Missing: D3D12\D3D12Core.dll, the Microsoft Direct3D 12 Agility SDK.
if "%MAD_NEEDS_STREAMLINE%"=="1" if not exist "%MAD_ROOT%\streamline\sl.interposer.dll" set "MAD_NEED=1" & echo Missing: streamline\sl.interposer.dll, NVIDIA Streamline for frame generation and Reflex.
if /i "%LARP_UPSCALER%"=="dlss" if not exist "%MAD_ROOT%\dlss\nvngx_dlss.dll" set "MAD_NEED=1" & echo Missing: dlss\nvngx_dlss.dll, NVIDIA DLSS.
if /i "%LARP_UPSCALER%"=="fsr" if not exist "%MAD_ROOT%\fsr\amd_fidelityfx_loader_dx12.dll" set "MAD_NEED=1" & echo Missing: fsr\amd_fidelityfx_loader_dx12.dll, AMD FSR.
if /i "%LARP_FRAME_GENERATOR%"=="fsr" if not exist "%MAD_ROOT%\fsr\amd_fidelityfx_framegeneration_dx12.dll" set "MAD_NEED=1" & echo Missing: fsr\amd_fidelityfx_framegeneration_dx12.dll, AMD FSR frame generation.
if not defined MAD_NEED goto :runtimes_ok
echo.
if defined MAD_TRIED goto :runtimes_failed
echo These files are downloaded from Microsoft, NVIDIA and AMD by scripts\get-runtimes.ps1.
choice /c YN /m "Download them now"
if errorlevel 2 goto :runtimes_failed
set "MAD_TRIED=1"
powershell -NoProfile -ExecutionPolicy Bypass -File "%MAD_ROOT%\scripts\get-runtimes.ps1"
echo.
goto :runtimes
:runtimes_failed
echo Run scripts\get-runtimes.ps1 first (right-click it, Run with PowerShell),
echo or install the runtimes on the launcher's Runtimes page. Then start this file again.
goto :fail
:runtimes_ok

rem Ray Reconstruction needs nvngx_dlssd.dll, which get-runtimes.ps1 leaves out unless asked.
if /i not "%LARP_RR%"=="on" goto :rr_ok
if exist "%MAD_ROOT%\dlss\nvngx_dlssd.dll" goto :rr_ok
echo This preset turns on DLSS Ray Reconstruction, which needs dlss\nvngx_dlssd.dll.
choice /c YN /m "Download it now (get-runtimes.ps1 -Components DLSSRR)"
if errorlevel 2 goto :rr_off
powershell -NoProfile -ExecutionPolicy Bypass -File "%MAD_ROOT%\scripts\get-runtimes.ps1" -Components DLSSRR
if exist "%MAD_ROOT%\dlss\nvngx_dlssd.dll" goto :rr_ok
:rr_off
echo Ray Reconstruction stays off for this run.
set "LARP_RR=off"
:rr_ok
echo.

rem ---- The same paths the launcher sets ----------------------------------------
set "MAD_BASE=%APPDATA%\app.madalbos.launcher"
if exist "%MAD_ROOT%\mad-albos-portable.txt" set "MAD_BASE=%MAD_ROOT%"
if exist "%MAD_ROOT%\launcher-config.json" set "MAD_BASE=%MAD_ROOT%"
if not defined LARP_DATA_DIR if exist "%MAD_GAME%\data\" set "LARP_DATA_DIR=%MAD_GAME%\data"
if not defined LARP_DATA_DIR if exist "%MAD_ROOT%\data\" set "LARP_DATA_DIR=%MAD_ROOT%\data"
if not defined LARP_DATA_DIR set "LARP_DATA_DIR=%MAD_BASE%\data"
rem The shader cache (several GB) stays in a "cache" folder beside mad-albos.exe, on the same drive,
rem not in %APPDATA% on C:. To share the launcher's cache in %APPDATA% instead, set MAD_CACHE_IN_APPDATA=1 here.
if not defined MAD_CACHE_IN_APPDATA set "MAD_CACHE_IN_APPDATA=0"
if not defined LARP_CACHE_DIR if not "%MAD_CACHE_IN_APPDATA%"=="1" set "LARP_CACHE_DIR=%MAD_ROOT%\cache"
if not defined LARP_CACHE_DIR set "LARP_CACHE_DIR=%MAD_BASE%\cache"
if not exist "%LARP_DATA_DIR%\" mkdir "%LARP_DATA_DIR%"
if not exist "%LARP_CACHE_DIR%\" mkdir "%LARP_CACHE_DIR%"

set "LARP_LOG=info"
set "NO_COLOR=1"
set "LARP_GAME_DIR=%MAD_GAME%"
set "LARP_SHADER_REPLACE=%MAD_ROOT%\shader-replace"
set "LARP_DLSS_PATH=%MAD_ROOT%\dlss"
set "LARP_FSR_PATH=%MAD_ROOT%\fsr"
set "LARP_XESS_PATH=%MAD_ROOT%\xess"
set "LARP_STREAMLINE_DIR="
if exist "%MAD_ROOT%\streamline\sl.interposer.dll" set "LARP_STREAMLINE_DIR=%MAD_ROOT%\streamline"
if not defined LARP_MNK_BINDINGS if exist "%MAD_GAME%\bindings.ini" set "LARP_MNK_BINDINGS=%MAD_GAME%\bindings.ini"
if not defined LARP_MNK_BINDINGS if exist "%LARP_DATA_DIR%\bindings.ini" set "LARP_MNK_BINDINGS=%LARP_DATA_DIR%\bindings.ini"
if not defined LARP_RT set "LARP_RT=hardware"

rem MFG-Unlocker (mfg\MFGUnlocker.dll, from get-runtimes.ps1): only for PLAY files that set MAD_USE_MFG=1.
set "LARP_MFG_UNLOCKER="
if not "%MAD_USE_MFG%"=="1" goto :mfg_done
if not defined LARP_STREAMLINE_DIR goto :mfg_done
if not exist "%MAD_ROOT%\mfg\MFGUnlocker.dll" echo Note: mfg\MFGUnlocker.dll is missing. An RTX 50 card does 3x on its own; an RTX 40 card stays at 2x.
if not exist "%MAD_ROOT%\mfg\MFGUnlocker.dll" goto :mfg_done
set "LARP_MFG_UNLOCKER=%MAD_ROOT%\mfg\MFGUnlocker.dll"
rem Keep the unlocker's own menu closed on the first start, as the launcher does.
if not exist "%MAD_ROOT%\RTX40MFG-UI.ini" (echo [Overlay]& echo FirstLaunchMenuShown=1)>"%MAD_ROOT%\RTX40MFG-UI.ini"
:mfg_done

rem ---- Screen shape (ASPECT_*.cmd) -------------------------------------------
call "%MAD_DIR%_aspect.cmd" apply
if errorlevel 1 goto :fail

rem ---- Log ----------------------------------------------------------------------
set "MAD_STAMP="
for /f %%T in ('powershell -NoProfile -Command "Get-Date -Format yyyyMMdd-HHmmss"') do set "MAD_STAMP=%%T"
if not exist "%MAD_ROOT%\logs\" mkdir "%MAD_ROOT%\logs"
set "MAD_LOG=%MAD_ROOT%\logs\%MAD_PRESET%-%MAD_STAMP%.log"
rem Keep the 20 newest logs.
powershell -NoProfile -Command "Get-ChildItem -LiteralPath $env:MAD_ROOT\logs -Filter *.log | Sort-Object LastWriteTime -Descending | Select-Object -Skip 20 | Remove-Item -Force -ErrorAction SilentlyContinue"

echo Screen shape : %MAD_ASPECT_TEXT%
echo Console      : %MAD_CONSOLE%
echo Upscaler     : %LARP_UPSCALER% (%LARP_UPSCALER_SCALE%)   Ray tracing: %LARP_RT%   Ray Reconstruction: %LARP_RR%
echo Frame gen    : %LARP_FRAME_GENERATION% (%LARP_FRAME_GENERATOR%)   Reflex: %LARP_REFLEX%
echo Log          : "%MAD_LOG%"
echo.
if "%MAD_PREPARE%"=="1" echo Preparing shaders only: the game does not start.
if not "%MAD_PREPARE%"=="1" echo Starting the game. The first start translates shaders: expect hitches and a red
echo progress bar for some minutes. Keep this window open while you play.
echo.

(echo MAD Albos preset %MAD_PRESET%, console %MAD_CONSOLE%& set LARP_& echo.)>"%MAD_LOG%" 2>&1
cd /d "%MAD_ROOT%"
if "%MAD_PREPARE%"=="1" goto :prepare
"%MAD_EXE%" run "%MAD_GAME%\game_scarlett_master.exe" --console %MAD_CONSOLE% --execute >>"%MAD_LOG%" 2>&1
goto :after_run
:prepare
rem PREPARE_SHADERS.cmd: translate the shaders (and warm the driver's pipelines) into this preset's cache
rem before playing, with the same settings, so the first start in the game does not wait on them.
echo Preparing shaders for %MAD_PRESET% before playing. This uses all CPU cores and can take 10-30 minutes.
"%MAD_EXE%" prepare-shaders --prepare-mode balanced "%MAD_GAME%" >>"%MAD_LOG%" 2>&1
:after_run
set "MAD_RC=%ERRORLEVEL%"
if "%MAD_RC%"=="0" goto :done

cmd /c exit %MAD_RC%
set "MAD_HEX=%=ExitCode%"
echo The game stopped with code 0x%MAD_HEX%. The last lines of the log:
echo.
powershell -NoProfile -Command "Get-Content -LiteralPath $env:MAD_LOG -Tail 15"
echo.
if /i "%MAD_HEX%"=="887A0005" echo 0x887A0005 is a lost graphics device. On NVIDIA run presets\NVIDIA_PROFILE.cmd once, then try again.
echo More help: GUIDE.md, section Troubleshooting. Full log: "%MAD_LOG%"
goto :end

:done
echo The game closed. Log: "%MAD_LOG%"
goto :end

:fail
echo.
echo Not started.
:end
echo.
pause
exit /b 0
