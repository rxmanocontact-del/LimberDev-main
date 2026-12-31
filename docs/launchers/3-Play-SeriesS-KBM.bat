@echo off
setlocal
title LimberDev - Series S (Keyboard + Mouse)
set "LIMBERDEV_ROOT=%~dp0"
if "%LIMBERDEV_ROOT:~-1%"=="\" set "LIMBERDEV_ROOT=%LIMBERDEV_ROOT:~0,-1%"

if not exist "%LIMBERDEV_ROOT%\game-dir.txt" (
    echo ERROR: game-dir.txt not found!
    echo Please run 1-Select-Game-Folder.bat first to choose your game folder.
    pause
    exit /b 1
)

rem game-dir.txt is UTF-8 (written by 1-Select-Game-Folder.bat): read it with code page 65001, then restore.
set "LIMBERDEV_OLD_CP="
for /f "tokens=2 delims=:." %%c in ('chcp') do set /a "LIMBERDEV_OLD_CP=%%c"
chcp 65001 >nul
set /p "LIMBERDEV_GAME_DIR="<"%LIMBERDEV_ROOT%\game-dir.txt"
if defined LIMBERDEV_OLD_CP chcp %LIMBERDEV_OLD_CP% >nul
set "LIMBERDEV_GAME_DIR=%LIMBERDEV_GAME_DIR:"=%"
if "%LIMBERDEV_GAME_DIR:~-1%"=="\" set "LIMBERDEV_GAME_DIR=%LIMBERDEV_GAME_DIR:~0,-1%"
set "LIMBERDEV_GAME_EXE=%LIMBERDEV_GAME_DIR%\game_scarlett_master.exe"

if not exist "%LIMBERDEV_GAME_EXE%" (
    echo ERROR: game_scarlett_master.exe not found at:
    echo   %LIMBERDEV_GAME_EXE%
    echo Please re-run 1-Select-Game-Folder.bat and pick the correct folder.
    pause
    exit /b 1
)

if not exist "%LIMBERDEV_ROOT%\cache" mkdir "%LIMBERDEV_ROOT%\cache"
if not exist "%LIMBERDEV_ROOT%\data" mkdir "%LIMBERDEV_ROOT%\data"
if not exist "%LIMBERDEV_ROOT%\logs" mkdir "%LIMBERDEV_ROOT%\logs"
if not exist "%LIMBERDEV_ROOT%\mods" mkdir "%LIMBERDEV_ROOT%\mods"

set "LIMBERDEV_CACHE_DIR=%LIMBERDEV_ROOT%\cache"
set "LIMBERDEV_DATA_DIR=%LIMBERDEV_ROOT%\data"
set "LIMBERDEV_DLSS_PATH=%LIMBERDEV_ROOT%\bin\dlss"
set "LIMBERDEV_FSR_PATH=%LIMBERDEV_ROOT%\bin\fsr"
set "LIMBERDEV_CONTROLS=mnk"
set "LIMBERDEV_CONTROLS_INI=%LIMBERDEV_ROOT%\controls.ini"
set "LIMBERDEV_PROMPTS=keys"
set "LIMBERDEV_MOUSE_CAMERA=direct"
set "LIMBERDEV_KEYBOARD_DRIVING=1"
set "LIMBERDEV_VEHICLE_AUTO_CENTER=0"
set "LIMBERDEV_PRELOAD_THREADS=high"

echo Starting LimberDev (Series S, Keyboard + Mouse)...
echo Game:     %LIMBERDEV_GAME_DIR%
echo Mode:     Keyboard + Mouse (PC key prompts, direct 1:1 mouse, keyboard driving)
echo Data:     %LIMBERDEV_DATA_DIR%
echo Cache:    %LIMBERDEV_CACHE_DIR%
echo In-game:  F1 = Settings, F3 = Overlay, F7 = 1st-Person, Alt+Enter = Fullscreen
echo.

pushd "%LIMBERDEV_ROOT%"
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$log = Join-Path (Join-Path $env:LIMBERDEV_ROOT 'logs') ('limberdev-seriess-kbm-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date)); Write-Host ('Log: ' + $log); & (Join-Path $env:LIMBERDEV_ROOT 'bin\limberdev.exe') run $env:LIMBERDEV_GAME_EXE --console series-s --execute 2>&1 | Tee-Object -LiteralPath $log; exit $LASTEXITCODE"
set "RC=%ERRORLEVEL%"
popd
if not "%RC%"=="0" (
    echo.
    echo LimberDev ended with code %RC%. Bundling the logs for a bug report:
    "%LIMBERDEV_ROOT%\bin\limberdev.exe" zip-logs
    echo Attach the zip named above to your report. Review it for personal information first.
    pause
)
exit /b %RC%