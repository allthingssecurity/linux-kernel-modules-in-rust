#!/bin/sh
# Runs inside the lab VM: swap for the Rust compiler on a 1 GB machine, then
# the tools the book uses to build modules and watch them: a C toolchain for
# the C twins, fio for the block device, strace, perf and bpftrace.
set -e
if ! swapon --show | grep -q /swapfile; then
  sudo fallocate -l 2G /swapfile && sudo chmod 600 /swapfile
  sudo mkswap /swapfile >/dev/null && sudo swapon /swapfile
  echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab >/dev/null
fi
export DEBIAN_FRONTEND=noninteractive
sudo apt-get update -qq
sudo -E apt-get install -y -qq build-essential git kmod fio strace bpftrace \
  linux-tools-common sysstat jq python3 rt-tests >/dev/null
echo "kernel $(uname -r)"
gcc --version | head -1; fio --version; strace -V | head -1; bpftrace --version
