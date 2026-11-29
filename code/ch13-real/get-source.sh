#!/bin/sh
# Fetch the whole v7.0 kernel source (read-only reference for chapters 12, 13
# and 17) and the perf build that matches the running kernel. Chapter 2's
# src.sh may already have made ~/src/linux-7.0 a sparse clone of rust/ and a
# few other paths; we reuse it and check out every path, so the tree stays
# the git clone chapter 17 fetches master into.
set -e
SRCSH=$(cd "$(dirname "$0")/../ch02-lab" && pwd)/src.sh
mkdir -p ~/src && cd ~/src
[ -d linux-7.0 ] || sh "$SRCSH" ~/src/linux-7.0
git -C linux-7.0 sparse-checkout disable
git -C linux-7.0 log -1 --format="%h %s"
dpkg -s linux-tools-"$(uname -r)" >/dev/null 2>&1 ||
    sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -q \
        linux-tools-"$(uname -r)"
perf --version
