#!/bin/sh
# How long does the probe module take to build? Three clean builds.
cd "$(dirname "$0")/../probe/hello"
for i in 1 2 3; do
  make clean >/dev/null
  /usr/bin/time -f "build $i: %e s wall, %M KB max RSS" make >/dev/null 2>/tmp/bt
  grep "^build" /tmp/bt
done
