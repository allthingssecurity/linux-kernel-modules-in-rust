#!/bin/sh
# Build, then boot a guest with the edu device and run guest.sh for the
# given steps (default: all five). Usage: ./run.sh [STEP...]
set -e
cd "$(dirname "$0")"
./build.sh
./vng-edu.sh ./guest.sh "${@:-1 2 3 4 5}"
