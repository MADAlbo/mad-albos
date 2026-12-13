@echo off
setlocal
rem NVIDIA_PROFILE: run once on an NVIDIA card, and again after a driver update if 0x887A0005 comes back.
rem It puts NVIDIA's shader heap setting into the driver profile of mad-albos.exe
rem ("mad-albos.exe nvprofile"). Without it the game can stop with 0x887A0005 (lost device).
rem Writing the profile needs administrator rights, so Windows asks for them first.
for %%I in ("%~dp0..") do set "MAD_EXE=%%~fI\mad-albos.exe"
if exist "%MAD_EXE%" goto :exe_ok
echo mad-albos.exe was not found at "%MAD_EXE%".
goto :end
:exe_ok

echo Step 1: writing the setting. Windows asks for administrator rights; choose Yes.
powershell -NoProfile -Command "try { $p = Start-Process -FilePath $env:MAD_EXE -ArgumentList 'nvprofile' -Verb RunAs -Wait -PassThru -WindowStyle Hidden; exit $p.ExitCode } catch { Write-Host 'Administrator rights were not given.'; exit 2 }"
set "MAD_RC=%ERRORLEVEL%"
if "%MAD_RC%"=="0" echo Done.
if "%MAD_RC%"=="1" echo The driver refused the setting.
if "%MAD_RC%"=="2" echo It needs administrator rights. Run this file again and choose Yes.
if "%MAD_RC%"=="3" echo Nothing to set here: no NVIDIA driver found.
echo.

echo Step 2: checking the result.
"%MAD_EXE%" nvprofile
echo.
echo "is set" or "written" above means you are ready to play.
:end
echo.
pause
