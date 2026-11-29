#!/bin/sh
# A full checkout of the kernel's master branch (fetched by fetch-src.sh) in
# its own worktree, ~/src/ch17-master, for the debugfs patch and its build check.
# Master needs bindgen >= 0.71.1 (scripts/min-tool-version.sh); Ubuntu 24.04
# has it as bindgen-0.71 in noble-updates.
set -e
SRC=$HOME/src/linux-7.0
WT=$HOME/src/ch17-master
MASTER=$(cat "$HOME/src/ch17-master.txt")
if [ ! -d "$WT" ]; then
  git -C "$SRC" worktree add --no-checkout -b ch17-debugfs-owner "$WT" "$MASTER"
  cd "$WT"
  git sparse-checkout disable 2>/dev/null || true
  git checkout ch17-debugfs-owner
fi
cd "$WT"
git log -1 --format='%h %cs %s'
grep -E "^\s+(rustc|bindgen)\)" -A1 scripts/min-tool-version.sh | tr -s ' '
dpkg -s bindgen-0.71 >/dev/null 2>&1 || sudo apt-get install -y -q bindgen-0.71
bindgen-0.71 --version
