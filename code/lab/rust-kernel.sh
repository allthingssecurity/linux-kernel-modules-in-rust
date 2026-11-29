#!/bin/sh
# Switch a lab VM to Ubuntu's Rust-enabled generic kernel and install the
# matching Rust toolchain, then reboot into it.  Usage: ./rust-kernel.sh NAME
cd "$(dirname "$0")"
NAME=${1:?usage: rust-kernel.sh NAME}
./copy-to.sh "$NAME" inside-rust-kernel.sh &&
  ./on.sh "$NAME" 'sh inside-rust-kernel.sh && sudo reboot' ; sleep 30
./wait.sh "$NAME" && ./on.sh "$NAME" 'uname -r; rustc-1.91 --version;
  grep "^CONFIG_RUST=" /boot/config-$(uname -r)'
