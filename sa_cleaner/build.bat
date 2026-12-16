@echo off
setlocal
title SA Cleaner V3 Build
echo ==========================================
echo          SA CLEANER V3
echo      Memory Control Utility
echo ==========================================
where cargo >nul 2>nul
if errorlevel 1 (
  echo [ERROR] Rust/Cargo is not installed.
  exit /b 1
)
cargo build --release
if errorlevel 1 (
  echo [ERROR] Build failed. See compiler output above.
  exit /b 1
)
echo.
echo [SUCCESS] target\release\sa_cleaner.exe
endlocal
pause
