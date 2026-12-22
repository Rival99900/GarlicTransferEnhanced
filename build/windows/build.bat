@echo off
setlocal EnableExtensions
title GarlicTransfer Enhanced - Windows build
rem The repository root is two folders up (build\windows).
cd /d "%~dp0..\.."

rem ============================================================================
rem  GarlicTransfer Enhanced Windows build, like .github/workflows/build.yml.
rem  Output in dist\release: the setup and the portable exe.
rem
rem      build.bat           checks, tests, setup and portable exe
rem      build.bat notest    without the checks and the tests
rem
rem  Requirements: Node.js 22+, Rust (https://rustup.rs) with the Visual Studio
rem  C++ build tools, and Python 3.10+ to fetch the packages of the bundled one.
rem  Tauri downloads NSIS the first time.
rem ============================================================================

set "RUNTESTS=1"
if /i "%~1"=="notest" set "RUNTESTS=0"

for %%T in (node npm cargo python) do (
    where %%T >nul 2>&1 || (
        echo [ERROR] %%T was not found on PATH. See the requirements at the top of this file.
        goto :fail
    )
)
node -e "process.exit(Number(process.versions.node.split('.')[0])>=22?0:1)" || (
    echo [ERROR] Node.js 22 or newer is needed.
    goto :fail
)

echo [BUILD] npm ci
call npm ci || goto :fail

if not exist build\windows-python\python.exe (
    call :python || goto :fail
)

if "%RUNTESTS%"=="1" (
    call npm run build:ui -- --dev || goto :fail
    call npm run build:resources || goto :fail
    call npm run verify || goto :fail
)

echo [BUILD] setup
call npx tauri build --target x86_64-pc-windows-msvc || goto :fail
echo [BUILD] portable exe
node scripts\build-portable.mjs || goto :fail
node scripts\release-files.mjs src-tauri\target\x86_64-pc-windows-msvc\release || goto :fail

echo.
echo   BUILD OK: dist\release
pause
exit /b 0

rem ---- The private Python of the app, in build\windows-python ----
:python
set "PYVER=3.12.10"
echo [PYTHON] bundling Python %PYVER%
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "$ErrorActionPreference='Stop'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12;" ^
  "Invoke-WebRequest -Uri 'https://www.python.org/ftp/python/%PYVER%/python-%PYVER%-embed-amd64.zip' -OutFile build/python-embed.zip;" ^
  "Expand-Archive -Path build/python-embed.zip -DestinationPath build/windows-python -Force" || exit /b 1
python -m pip download --only-binary=:all: --python-version 312 --platform win_amd64 "cryptography==44.0.3" "psutil>=7.0.0,<8.0.0" --dest build/wheels || exit /b 1
rem Python reads only what its ._pth file names: ".." is the folder of poc.
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.IO.Compression.FileSystem;" ^
  "Get-ChildItem build/wheels/*.whl | ForEach-Object { Copy-Item $_ build/wheel.zip -Force; Expand-Archive -Path build/wheel.zip -DestinationPath build/windows-python -Force };" ^
  "Remove-Item build/wheel.zip; Add-Content -Path build/windows-python/python312._pth -Value '..'" || exit /b 1
build\windows-python\python.exe -c "import cffi, cryptography, psutil; print('  Python and its packages OK')" || exit /b 1
exit /b 0

:fail
echo.
echo   BUILD FAILED - see the message above
pause
exit /b 1
