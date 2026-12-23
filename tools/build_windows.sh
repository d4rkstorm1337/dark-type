#!/usr/bin/env bash
# Compile DARK-TYPE pour Windows x64 (MSVC via cargo-xwin) et prépare
# dist/DARK-TYPE-windows-x64/ + dist/DARK-TYPE-windows-x64.zip.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="$ROOT/dist"
PKG_NAME="DARK-TYPE-windows-x64"
PKG_DIR="$OUT_DIR/$PKG_NAME"
ZIP_PATH="$OUT_DIR/$PKG_NAME.zip"
TARGET="x86_64-pc-windows-msvc"
EXE="$ROOT/target/$TARGET/release/dark-type.exe"

if ! command -v cargo-xwin >/dev/null 2>&1 && [ ! -x "${HOME}/.cargo/bin/cargo-xwin" ]; then
  echo "[windows] cargo-xwin manquant : cargo install cargo-xwin --locked" >&2
  exit 1
fi
CARGO_XWIN="$(command -v cargo-xwin || echo "${HOME}/.cargo/bin/cargo-xwin")"

echo "[windows] build release $TARGET..."
# CRT statique pour un exe autonome (pas de VCRUNTIME140.dll / UCRT à installer).
(
  cd "$ROOT"
  RUSTFLAGS="-C target-feature=+crt-static" "$CARGO_XWIN" build --release --target "$TARGET"
)

if [ ! -f "$EXE" ]; then
  echo "[windows] binaire introuvable : $EXE" >&2
  exit 1
fi

echo "[windows] préparation de $PKG_DIR..."
rm -rf "$PKG_DIR" "$ZIP_PATH"
mkdir -p "$PKG_DIR"
cp "$EXE" "$PKG_DIR/DARK-TYPE.exe"
cp -a "$ROOT/assets" "$PKG_DIR/assets"

cat > "$PKG_DIR/LISEZMOI.txt" <<'EOF'
DARK-TYPE - Windows x64
========================
Lancement : double-cliquer sur DARK-TYPE.exe.
Le dossier "assets" doit rester à côté de DARK-TYPE.exe.

Prérequis : Windows 10/11 64 bits, carte graphique Vulkan/DX12 à jour.
Le CRT Visual Studio est lié statiquement : aucun runtime VC++ à installer.

Options utiles :
  DARK-TYPE.exe --players 2
  DARK-TYPE.exe --chapter 10 --boss
  DARK-TYPE.exe --cheat
  DARK-TYPE.exe --weak
  DARK-TYPE.exe --screenshot capture.png --shot-delay 6

La configuration des touches est enregistrée dans controls.cfg (dossier courant).
EOF

echo "[windows] création de $ZIP_PATH..."
(
  cd "$OUT_DIR"
  zip -qr "$PKG_NAME.zip" "$PKG_NAME"
)
echo "[windows] OK : $PKG_DIR/DARK-TYPE.exe et $ZIP_PATH ($(du -h "$ZIP_PATH" | cut -f1))"
