#!/usr/bin/env bash
# Starts the app on a virtual screen with a software driver, takes a picture,
# and closes the window as a desktop does. For the workflow of Linux only.
#
#   linux-start.sh <x11|x11-gl|wayland> <lanjut> <data folder> <folder for pictures>
set -euo pipefail

kind=$1
app=$2
export LANJUT_DATA_DIR=$3
out=$4

mkdir -p "$out"
XDG_RUNTIME_DIR=$(mktemp -d)
export XDG_RUNTIME_DIR
chmod 700 "$XDG_RUNTIME_DIR"
export LIBGL_ALWAYS_SOFTWARE=1
unset DISPLAY WAYLAND_DISPLAY
log=$out/$kind.log

started=()
trap 'kill "${started[@]}" 2>/dev/null || true' EXIT

fail() {
  echo "FAILED ($kind): $1"
  tail -n 60 "$log" || true
  ps -o pid,stat,time,wchan:20,cmd -u "$(id -u)" || true
  if [ -n "${DISPLAY:-}" ]; then
    xwininfo -root -tree || true
  fi
  picture fail || true
  # Shows if the Vulkan driver draws for another program on this screen.
  if [ "$kind" = x11 ] && command -v vkcube >/dev/null; then
    kill "${pid:-}" 2>/dev/null || true
    sleep 2
    vkcube >"$out/vkcube.log" 2>&1 &
    started+=($!)
    sleep 6
    picture vkcube || true
  fi
  exit 1
}

# Runs a command until it works, for some seconds.
wait_for() {
  for _ in $(seq 1 120); do
    "$@" >/dev/null 2>&1 && return 0
    sleep 0.5
  done
  return 1
}

if [ "$kind" != wayland ]; then
  # Without a Vulkan driver, the app takes OpenGL.
  if [ "$kind" = x11-gl ]; then
    export VK_DRIVER_FILES=/nowhere VK_ICD_FILENAMES=/nowhere
  fi
  export DISPLAY=:77
  Xvfb :77 -screen 0 1440x928x24 >"$out/xvfb.log" 2>&1 &
  started+=($!)
  wait_for xdotool getdisplaygeometry || fail "no virtual screen"
  openbox >"$out/openbox.log" 2>&1 &
  started+=($!)
  wait_for wmctrl -m || fail "no window manager"
  # wmctrl of Debian crashes when it lists the windows, so xdotool finds them.
  window_id() { xdotool search --onlyvisible --name '^Lanjut$' | tail -n 1; }
  has_window() { [ -n "$(window_id)" ]; }
  picture() { import -window root "$out/$kind-$1.png"; }
  close_window() { wmctrl -i -c "$(window_id)"; }
  click() { xdotool mousemove "$1" "$2" click 1; }
else
  export WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman
  echo 'output HEADLESS-1 resolution 1440x928' >"$out/sway.conf"
  # The copy has no rights of its own, which a container refuses.
  cp "$(command -v sway)" "$XDG_RUNTIME_DIR/sway"
  "$XDG_RUNTIME_DIR/sway" --config "$out/sway.conf" >"$out/sway.log" 2>&1 &
  started+=($!)
  find_sway() {
    SWAYSOCK=$(find "$XDG_RUNTIME_DIR" -name 'sway-ipc*' | head -n 1)
    display=$(find "$XDG_RUNTIME_DIR" -name 'wayland-?' | head -n 1)
    [ -n "$SWAYSOCK" ] && [ -n "$display" ]
  }
  wait_for find_sway || { cat "$out/sway.log"; fail "no compositor"; }
  export SWAYSOCK
  WAYLAND_DISPLAY=$(basename "$display")
  export WAYLAND_DISPLAY
  has_window() { swaymsg -t get_tree | grep -q '"app_id": "lanjut-desktop"'; }
  picture() { grim "$out/$kind-$1.png"; }
  close_window() { swaymsg '[app_id="lanjut-desktop"] kill'; }
  click() {
    swaymsg "seat - cursor set $1 $2" && swaymsg 'seat - cursor press button1' &&
      swaymsg 'seat - cursor release button1'
  }
fi

"$app" >"$log" 2>&1 &
pid=$!
started+=("$pid")
wait_for has_window || fail "no window"
echo "the window came after $SECONDS s"

# The splash and a slow software driver need time. Only the middle of the page
# counts, because the frame of the desktop has many colors by itself.
is_drawn() {
  sleep 2
  picture library
  colors=$(convert "$out/$kind-library.png" -crop 1000x600+300+200 +repage -format %k info:)
  echo "colors in the page after $SECONDS s: $colors"
  [ "$colors" -gt 300 ]
}
for _ in $(seq 1 15); do
  kill -0 "$pid" 2>/dev/null || fail "the app ended by itself"
  is_drawn && break
done
is_drawn || fail "the window stays empty"
echo "the page came after $SECONDS s"

# An open résumé takes another way to the close. The first card is at this point.
click 390 400 || echo "no click on this screen"
sleep 4
picture editor
changed=$(compare -metric AE "$out/$kind-library.png" "$out/$kind-editor.png" null: 2>&1 || true)
echo "pixels that the click changed ($kind): $changed"

close_window
for _ in $(seq 1 40); do
  kill -0 "$pid" 2>/dev/null || break
  sleep 0.5
done
kill -0 "$pid" 2>/dev/null && fail "the window did not close"
code=0
wait "$pid" || code=$?
[ "$code" = 0 ] || fail "the app ended with $code"
grep -qi 'panicked' "$log" && fail "a panic"
echo "PASSED ($kind): window, picture, close"
