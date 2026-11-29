#!/bin/sh
# Build chapter 13's one tool. Ubuntu's cargo-1.91; no crates to fetch.
set -e
cd "$(dirname "$0")/binderctl"
cargo-1.91 build --release --offline -q
ls -l target/release/binderctl
