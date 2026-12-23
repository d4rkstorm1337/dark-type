#!/usr/bin/env bash
# Construit DARK-TYPE-x86_64.AppImage (Linux x86_64) dans dist/.
# Dépendances : cargo, python3 + Pillow, curl, binutils (strip).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="DARK-TYPE"
APP_ID="dark-type"
ARCH="x86_64"
APP_DIR="$ROOT/target/appimage/${APP_NAME}.AppDir"
OUT_DIR="$ROOT/dist"
OUT="$OUT_DIR/${APP_NAME}-${ARCH}.AppImage"
TOOLS_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/${APP_ID}-appimage"
APPIMAGETOOL_URL="https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-${ARCH}.AppImage"

echo "[appimage] build release Rust..."
(cd "$ROOT" && cargo build --release)

echo "[appimage] préparation de l'AppDir..."
rm -rf "$APP_DIR"
mkdir -p \
  "$APP_DIR/usr/bin" \
  "$APP_DIR/usr/lib" \
  "$APP_DIR/usr/share/${APP_ID}" \
  "$APP_DIR/usr/share/icons/hicolor/512x512/apps"

install -Dm755 "$ROOT/target/release/dark-type" "$APP_DIR/usr/bin/dark-type"
# Allège le binaire sans toucher au binaire Cargo d'origine.
strip --strip-unneeded "$APP_DIR/usr/bin/dark-type" || true

# Assets du jeu (le binaire les résout via APPDIR ou ../share/dark-type/assets).
cp -a "$ROOT/assets" "$APP_DIR/usr/share/${APP_ID}/assets"

# Bibliothèques non système à embarquer (on laisse glibc et les pilotes système).
while IFS= read -r lib; do
  [ -n "$lib" ] || continue
  base="$(basename "$lib")"
  case "$base" in
    libc.so.*|libm.so.*|ld-linux*|libpthread.so.*|libdl.so.*|librt.so.*|libresolv.so.*|libutil.so.*)
      continue
      ;;
  esac
  cp -L "$lib" "$APP_DIR/usr/lib/$base"
done < <(ldd "$ROOT/target/release/dark-type" | awk '/=> \// {print $3}')

# Icône 512x512 depuis l'illustration du menu.
python3 - "$ROOT" "$APP_DIR" <<'PY'
import sys
from pathlib import Path
from PIL import Image

root = Path(sys.argv[1])
appdir = Path(sys.argv[2])
src = root / "assets/ui/menu_source.jpg"
if not src.is_file():
    src = root / "assets/ui/menu_bg.png"
im = Image.open(src).convert("RGB")
w, h = im.size
s = min(w, h)
left = (w - s) // 2
top = (h - s) // 2
icon = im.crop((left, top, left + s, top + s)).resize((512, 512), Image.LANCZOS)
icon.save(appdir / "dark-type.png")
icon.save(appdir / "usr/share/icons/hicolor/512x512/apps/dark-type.png")
PY

cat > "$APP_DIR/AppRun" <<'EOF'
#!/bin/sh
set -e
HERE="${APPDIR:-$(dirname "$(readlink -f "$0")")}"
if [ -d "$HERE/usr/lib" ]; then
  export LD_LIBRARY_PATH="$HERE/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
exec "$HERE/usr/bin/dark-type" "$@"
EOF
chmod +x "$APP_DIR/AppRun"

cat > "$APP_DIR/dark-type.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=DARK-TYPE
Comment=Shoot'em up spatial 3D (Bevy / Vulkan)
Exec=dark-type
Icon=dark-type
Terminal=false
Categories=Game;ActionGame;ArcadeGame;
StartupWMClass=DARK-TYPE
EOF

echo "[appimage] récupération d'appimagetool..."
mkdir -p "$TOOLS_DIR"
TOOL_APPIMAGE="$TOOLS_DIR/appimagetool-${ARCH}.AppImage"
TOOL_RUN="$TOOLS_DIR/squashfs-root/AppRun"
if [ ! -x "$TOOL_RUN" ]; then
  if [ ! -x "$TOOL_APPIMAGE" ]; then
    curl -fsSL "$APPIMAGETOOL_URL" -o "$TOOL_APPIMAGE"
    chmod +x "$TOOL_APPIMAGE"
  fi
  (cd "$TOOLS_DIR" && "$TOOL_APPIMAGE" --appimage-extract >/dev/null)
fi

mkdir -p "$OUT_DIR"
rm -f "$OUT"
echo "[appimage] génération de $OUT..."
ARCH="$ARCH" "$TOOL_RUN" --no-appstream "$APP_DIR" "$OUT"
chmod +x "$OUT"
echo "[appimage] OK : $OUT ($(du -h "$OUT" | cut -f1))"
