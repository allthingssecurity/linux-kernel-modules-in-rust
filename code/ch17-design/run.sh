#!/bin/sh
# Chapter 17 from start to end, on a lab VM with Ubuntu's 7.0.0-44 kernel.
# Nothing here loads a module, and nothing is sent anywhere.
#   1. fetch-src.sh       v7.0 worktree (sparse) and today's master
#   2. master-tree.sh     full master worktree, bindgen-0.71
#   3. tools/tools.sh     rustfmt, clippy, W=1, checkpatch, rustdoc on rlog9
#   4. tools/rustdoc.sh   rustdoc for rlog9 by hand
#   5. patch/make-patch.sh, patch/check-patch.sh   the debugfs patch
#   6. patch/build-check.sh base, then patch       compile check on master
set -e
cd "$(dirname "$0")"
./fetch-src.sh
./master-tree.sh
tools/tools.sh
tools/rustdoc.sh
patch/make-patch.sh
patch/check-patch.sh
patch/build-check.sh base
patch/build-check.sh patch
