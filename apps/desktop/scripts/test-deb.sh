#!/usr/bin/env bash
# Tests the package for Debian and Ubuntu: installs it with apt, starts the app
# on a virtual screen, upgrades it, and removes it. With the .deb of the older
# Lanjut, it installs that one first, and then puts ours over it in the way of
# the updater of the older app, which calls dpkg and not apt. It changes the system, so run it as root in a new container only.
#
#   docker run --rm -v "$PWD/apps/desktop:/desktop:ro" -v <folder>:/out ubuntu:24.04 \
#     /desktop/scripts/test-deb.sh <deb> <data of the example "invented"> [deb of the older Lanjut]
#
# The paths are those in the container. The pictures go to /out.
set -euo pipefail

deb=$1
data=$2
old=${3:-}
name=lanjut
here=$(dirname "$0")
export DEBIAN_FRONTEND=noninteractive
failed=0

[ -f /.dockerenv ] || { echo "Run this in a container."; exit 1; }

check() {
  local what=$1
  shift
  if "$@"; then echo "ok: $what"; else
    echo "FAILED: $what"
    failed=1
  fi
}
none() { [ -z "$1" ] || { echo "$1"; return 1; }; }
installed() { [ "$(dpkg-query -W -f '${Status}' "$1" 2>/dev/null)" = "install ok installed" ]; }
files_of() { dpkg -L "$1" | while read -r file; do [ -d "$file" ] || echo "$file"; done; }
quiet() { "$@" >>/out/apt.log 2>&1; }
install() { quiet apt-get install -y "$@"; }
# A package with other numbers, for the upgrade.
renumber() {
  dpkg-deb -R "$deb" /tmp/newer
  sed -i 's/^Version: .*/Version: 99.0.0/' /tmp/newer/DEBIAN/control
  dpkg-deb --root-owner-group -b /tmp/newer /tmp/newer.deb >/dev/null
}
# What the two versions keep for a person. Only the owner may change it.
work_of() { cat /home/person/.local/share/{Lanjut,com.rimzzlabs.lanjut}/work; }

apt-get update >/out/apt.log 2>&1
useradd --create-home person
for folder in Lanjut com.rimzzlabs.lanjut; do
  mkdir -p "/home/person/.local/share/$folder"
  echo "$folder" >"/home/person/.local/share/$folder/work"
done
chown -R person /home/person
before=$(work_of)

cp "$deb" /tmp/package.deb
if [ -n "$old" ]; then
  cp "$old" /tmp/old.deb
  check "apt installs the older app" install /tmp/old.deb
  files_of $name | sort >/tmp/old-files
  check "dpkg alone puts the package over the older app" quiet dpkg -i /tmp/package.deb
  check "no file of the older app stays" none "$(comm -23 /tmp/old-files <(files_of $name | sort) |
    while read -r file; do [ ! -e "$file" ] || echo "$file"; done)"
else
  check "apt installs the package" install /tmp/package.deb
fi
check "the system has the package" installed $name
check "each library is there" none "$(ldd /usr/bin/$name | grep 'not found' || true)"
check "the files belong to root, and no other person can write them" none \
  "$(files_of $name | xargs -d '\n' stat -c '%U:%G %a %n' | grep -vE '^root:root (644|755) ' || true)"

# The tools of the test come after the package, so they hide no missing library.
# Each desktop has Vulkan. Only the updater of the older app does not bring it.
apt-get install -y --no-install-recommends libvulkan1 mesa-vulkan-drivers dbus imagemagick openbox \
  procps wmctrl x11-utils xdotool xvfb grim sway >>/out/apt.log 2>&1
chmod 777 /out
for kind in x11 x11-gl wayland; do
  cp -r "$data" "/tmp/data-$kind"
  chown -R person "/tmp/data-$kind"
  check "the app starts on $kind" su person -c \
    "'$here/linux-start.sh' $kind /usr/bin/$name /tmp/data-$kind /out >/out/start-$kind.txt 2>&1"
done

renumber
check "apt upgrades the package" install /tmp/newer.deb
check "the new version is there" test "$(dpkg-query -W -f '${Version}' $name)" = 99.0.0

apt-get remove -y $name >>/out/apt.log 2>&1
check "the package is gone" eval "! installed $name"
check "no file stays" none "$(find / -xdev \( -path /proc -o -path /out -o -path /tmp -o -path /desktop -o -path /home \) -prune \
  -o \( -iname '*lanjut*' -print \) | grep -v '^/var/lib/apt' || true)"
check "nothing of the package waits for a purge" none "$(dpkg -l $name 2>/dev/null | grep '^rc' || true)"
check "the work of the person is as before" test "$before" = "$(work_of)"
[ "$failed" = 0 ] && echo PASSED
exit "$failed"
