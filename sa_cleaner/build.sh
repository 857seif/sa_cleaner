#!/usr/bin/env bash
set -euo pipefail
echo "=========================================="
echo "             SA CLEANER V3"
echo "=========================================="
for cmd in cargo rustup x86_64-w64-mingw32-g++ x86_64-w64-mingw32-gcc; do
  command -v "$cmd" >/dev/null 2>&1 || { echo "[ERROR] Missing required command: $cmd"; exit 1; }
done
TARGET="x86_64-pc-windows-gnu"
rustup target list --installed | grep -q "$TARGET" || rustup target add "$TARGET"
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++
export AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
cargo build --release --target "$TARGET"
OUT="target/$TARGET/release/sa_cleaner.exe"
test -f "$OUT"
cp "$OUT" ../sa_cleaner.exe
echo "[SUCCESS] Built and copied: ../sa_cleaner.exe"
