@echo off
rem ASPECT_16x9_NATIVE: A normal 16:9 monitor (1920x1080, 2560x1440, 3840x2160). Ultrawide patches off. This is the default.
rem Saves the screen shape for every PLAY file and sets ultrawide\uw-options.ini beside mad-albos.exe.
call "%~dp0_aspect.cmd" choose 16x9_NATIVE
pause
