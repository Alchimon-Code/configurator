@echo off
chcp 65001 >nul
setlocal
set "ROOT=%~dp0"
if exist "%ROOT%..\ConfRust.exe" (
  start "" "%ROOT%..\ConfRust.exe" %*
  exit /b 0
)
if exist "%ROOT%target\release\confrust.exe" (
  start "" "%ROOT%target\release\confrust.exe" %*
  exit /b 0
)
echo [ConfRust] Готовый ConfRust.exe не найден. Выполняется сборка…
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
pushd "%ROOT%"
cargo run --release -- %*
popd
