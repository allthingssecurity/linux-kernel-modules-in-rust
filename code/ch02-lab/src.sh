#!/bin/sh
# Fetch the v7.0 sources this book reads (the kernel crate, samples,
# scripts, one DRM file): a shallow clone that checks out only those
# paths. git.kernel.org ignores --filter, so it still downloads ~300 MB.
# Usage: sh src.sh [DEST]
set -e
DEST=${1:-$HOME/src/linux-7.0}
URL=https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git
git -c advice.detachedHead=false clone -q --depth 1 --branch v7.0 \
  --filter=blob:none --sparse "$URL" "$DEST" 2>/dev/null
cd "$DEST"
git sparse-checkout set --no-cone /Makefile /rust/ /samples/rust/ \
  /scripts/ /Documentation/rust/ /drivers/gpu/drm/drm_panic_qr.rs
git log -1 --format="%h %s"
du -sh "$DEST"
