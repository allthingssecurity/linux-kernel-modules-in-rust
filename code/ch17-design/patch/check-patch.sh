#!/bin/sh
# What a maintainer's tools say about the patch in out/: checkpatch.pl,
# get_maintainer.pl (both from master), and whether it applies to v7.0.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
P=$(ls "$HERE"/out/0001-*.patch)
M=$HOME/src/ch17-master
V7=$HOME/src/ch17-linux
echo "== the patch"
sed -n '1,/^---$/p' "$P" | head -12
sed -n '/^---$/,/^diff/p' "$P"
echo "== checkpatch.pl --strict (master)"
"$M/scripts/checkpatch.pl" --strict "$P" || true
echo "== get_maintainer.pl (master)"
(cd "$M" && ./scripts/get_maintainer.pl --no-rolestats "$P") || true
echo "== git apply --check against v7.0"
(cd "$V7" && git apply --check -v "$P" 2>&1 | tail -6) || true
echo "== git apply --check against master"
(cd "$M" && git stash -q 2>/dev/null; git checkout -q --detach \
  "$(cat "$HOME/src/ch17-master.txt")" && git apply --check -v "$P" 2>&1 |
  tail -3; git checkout -q ch17-debugfs-owner)
