@echo off
chcp 65001 >nul
setlocal
set "ROOT=%~dp0"
if exist "%ROOT%target\release\confrust.exe" (
  "%ROOT%target\release\confrust.exe" %*
) else (
  echo [ConfRust] Release-бинарник не найден. Запустите: cargo build --release
  set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
  pushd "%ROOT%"
  cargo run --release -- %*
  popd
)
