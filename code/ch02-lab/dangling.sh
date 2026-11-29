#!/bin/sh
# Reproduce the first build on a fresh VM, before rust-kernel.sh learned to
# fix Ubuntu's headers: remove the link it adds, build, put the link back.
K=7.0.0-44-generic
LINK=/usr/src/linux-hwe-7.0-lib-rust-$K
restore() { sudo ln -sfn "linux-lib-rust-$K" "$LINK"; }
trap restore EXIT
sudo rm "$LINK"
H=/usr/src/linux-headers-$K
echo "\$ ls -l $H/rust"
ls -l "$H/rust" | awk "{print \$(NF-2), \$(NF-1), \$NF}"
echo "\$ ls $H/rust/"
ls "$H/rust/" 2>&1 || true
cd "$(dirname "$0")/../probe/hello"
make clean >/dev/null 2>&1 || true
echo "\$ make"
make 2>&1 || echo "make failed: $?"
