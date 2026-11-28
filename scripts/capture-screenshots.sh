#!/usr/bin/env bash
# Takes README screenshots of FileBox running on a virtual X server (Xvfb).
#
# It builds a throwaway home folder with sample files and a throwaway config
# directory, so the screenshots never show real user data.
#
# Usage: scripts/capture-screenshots.sh [output-dir]
# Environment overrides: BIN (executable), CLICK_X / CLICK_Y (point clicked to
# select the sample file in the file list, in window coordinates).
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
BIN=${BIN:-$ROOT/target/release/filebox}
OUT=${1:-$ROOT/docs/screenshots}
CLICK_X=${CLICK_X:-300}
CLICK_Y=${CLICK_Y:-200}
DISPLAY_NUM=${DISPLAY_NUM:-99}

WORK=$(mktemp -d)
mkdir -p "$OUT"
# Keep the logs next to the screenshots so failed CI runs can be diagnosed.
save_logs() {
  mkdir -p "$OUT/diagnostics"
  cp "$WORK"/*.log "$OUT/diagnostics/" 2>/dev/null || true
}
export HOME="$WORK/home"
export XDG_CONFIG_HOME="$WORK/config"
export DISPLAY=":$DISPLAY_NUM"
export LIBGL_ALWAYS_SOFTWARE=1
unset APPDATA USERPROFILE OneDrive

# Sample home folder.
mkdir -p "$HOME"/{Documents,Downloads,Music,Pictures,Videos,Projects/filebox}
cat > "$HOME/Welcome.md" <<'TEXT'
# Welcome to FileBox

FileBox is a desktop file manager written in Rust.

- Browse folders with the sidebar, breadcrumbs or the address bar
- Copy, cut, paste and rename with the keyboard
- Preview text files without opening them

Enjoy!
TEXT
printf 'Q4 report\n\nRevenue grew 12% compared to last quarter.\n' > "$HOME/Documents/Q4 report.txt"
printf 'month,income,expenses\njan,4200,3100\nfeb,4350,2980\nmar,4710,3260\n' > "$HOME/Documents/Budget 2026.csv"
head -c 2400000 /dev/urandom > "$HOME/Downloads/filebox-1.0.0-windows-x64.zip"
head -c 350000 /dev/urandom > "$HOME/Pictures/holiday.jpg"
printf '[package]\nname = "filebox"\nversion = "1.0.0"\n' > "$HOME/Projects/filebox/Cargo.toml"
printf '# filebox\n\nA desktop file manager.\n' > "$HOME/Projects/filebox/README.md"

Xvfb ":$DISPLAY_NUM" -screen 0 1280x800x24 >"$WORK/xvfb.log" 2>&1 &
XVFB_PID=$!
trap 'save_logs; kill $XVFB_PID 2>/dev/null || true; rm -rf "$WORK"' EXIT
sleep 2

# capture <file-name> <theme> <click:0|1>
capture() {
  local name=$1 theme=$2 click=$3
  mkdir -p "$XDG_CONFIG_HOME/FileBox"
  cat > "$XDG_CONFIG_HOME/FileBox/settings.txt" <<SETTINGS
show_hidden=0
show_details=1
show_preview=1
recursive_search=0
sort_column=name
sort_order=asc
theme=$theme
SETTINGS
  printf '%s\n' "$HOME/Projects" "$HOME/Documents" > "$XDG_CONFIG_HOME/FileBox/bookmarks.txt"

  "$BIN" >"$WORK/app.log" 2>&1 &
  local pid=$!
  local win=""
  for _ in $(seq 60); do
    win=$(xdotool search --name 'FileBox' 2>/dev/null | head -n 1 || true)
    [ -n "$win" ] && break
    sleep 1
  done
  if [ -z "$win" ]; then
    echo "FileBox window not found; app log follows:" >&2
    cat "$WORK/app.log" >&2 || true
    ps aux >"$WORK/ps.log" || true
    xdotool search --name '.*' >"$WORK/windows.log" 2>&1 || true
    return 1
  fi
  sleep 3
  if [ "$click" = 1 ]; then
    xdotool mousemove --window "$win" "$CLICK_X" "$CLICK_Y" click 1
    sleep 2
  fi
  import -window "$win" "$OUT/$name.png"
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  echo "saved $OUT/$name.png"
}

capture main-dark dark 1
capture main-light light 1
