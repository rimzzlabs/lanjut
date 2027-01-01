#!/usr/bin/env bash
# Tests the package for Debian and Ubuntu: installs it with apt, starts the app
# on a virtual screen, upgrades it, installs the older Lanjut beside it, and
# removes it. It changes the system, so run it as root in a new container only.
#
#   docker run --rm -v "$PWD/apps/desktop:/desktop:ro" -v <folder>:/out ubuntu:24.04 \
#     /desktop/scripts/test-deb.sh <deb> <data of the example "invented"> [deb of the older Lanjut]
#
# The paths are those in the container. The pictures go to /out.
set -euo pipefail

deb=$1
data=$2
old=${3:-}
name=lanjut-desktop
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
# What the two apps keep for a person. Only the owner may change it.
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
check "apt installs the package" install /tmp/package.deb
check "each library is there" none "$(ldd /usr/bin/$name | grep 'not found' || true)"
check "the files belong to root, and no other person can write them" none \
  "$(files_of $name | xargs -d '\n' stat -c '%U:%G %a %n' | grep -vE '^root:root (644|755) ' || true)"

# The tools of the test come after the package, so they hide no missing library.
apt-get install -y --no-install-recommends dbus imagemagick openbox procps wmctrl x11-utils \
  xdotool xvfb grim sway >>/out/apt.log 2>&1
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

if [ -n "$old" ]; then
  # Two packages with one file in both do not install. The older app needs a
  # web view, which says nothing about that, so its libraries stay out.
  check "the older app installs after ours" quiet dpkg -i --force-depends "$old"
  check "no file is in both" none "$(comm -12 <(files_of $name | sort) <(files_of lanjut | sort))"
  dpkg -r $name >>/out/apt.log 2>&1
  check "the older app stays without ours" test -x /usr/bin/lanjut
  check "ours installs after the older app" quiet dpkg -i --force-depends /tmp/package.deb
  check "both are installed" eval "installed lanjut && test -x /usr/bin/lanjut && test -x /usr/bin/$name"
  dpkg -r lanjut >>/out/apt.log 2>&1
  check "ours stays without the older app" test -x /usr/bin/$name
fi

apt-get remove -y $name >>/out/apt.log 2>&1
check "the package is gone" eval "! installed $name"
check "no file stays" none "$(find / -xdev \( -path /proc -o -path /out -o -path /tmp -o -path /desktop -o -path /home \) -prune \
  -o \( -iname '*lanjut*' -print \) | grep -v '^/var/lib/apt' || true)"
check "nothing of the package waits for a purge" none "$(dpkg -l $name 2>/dev/null | grep '^rc' || true)"
check "the work of the person is as before" test "$before" = "$(work_of)"
[ "$failed" = 0 ] && echo PASSED
exit "$failed"
