#!/bin/sh
# Fetch only the Apple GPU driver and the kernel crate from Asahi Linux's
# kernel at the release closest to 7.0 (out of tree, read-only).
set -e
TAG=${1:-asahi-7.0.13-1}
cd ~/src
[ -d asahi ] || git clone -q --depth 1 --filter=blob:none --no-checkout \
    --branch $TAG https://github.com/AsahiLinux/linux asahi
cd asahi
git sparse-checkout set --no-cone /drivers/gpu/drm/asahi/ /rust/kernel/
git checkout -q $TAG
git log -1 --format="%H %cd"
