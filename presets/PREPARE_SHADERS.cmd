@echo off
rem PREPARE_SHADERS: compiles the shaders for one PLAY preset before you play, so the first start
rem does not sit at the red "Compiling pipelines" bar. Run it once per preset you use, and again
rem after a new MAD Albos version or a graphics driver update. The game does not start.
setlocal
echo Which preset do you play with? Type its name as in the PLAY_ file, for example ULTRA.
echo.
for %%F in ("%~dp0PLAY_*.cmd") do echo   %%~nF
echo.
set /p "MAD_PICK=Preset: PLAY_"
if not exist "%~dp0PLAY_%MAD_PICK%.cmd" (echo There is no PLAY_%MAD_PICK%.cmd. & pause & exit /b 1)
set "MAD_PREPARE=1"
call "%~dp0PLAY_%MAD_PICK%.cmd"
