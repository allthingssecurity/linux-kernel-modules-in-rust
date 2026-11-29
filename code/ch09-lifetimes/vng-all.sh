#!/bin/sh
# On knest1: build for the generic kernel, then run every unload test in
# its own vng boot (an oops can leave a guest unusable). Prints all output.
cd "$(dirname "$0")"
KVER=7.0.0-44-generic ./build.sh >/dev/null 2>&1 ||
  { echo "build failed"; exit 1; }
for c in "$@"; do
  ./vng.sh ./guest.sh $c 2>&1 | tr -d '\r'
  echo "== (vng exit status $?)"
done
