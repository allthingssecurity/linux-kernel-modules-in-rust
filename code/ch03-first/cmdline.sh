#!/bin/sh
# What does Kbuild run for a .rs file? Rebuild ch03_hello with V=1 and
# print the rustc command, one argument per line.
set -e
cd "$(dirname "$0")/hello"
make clean >/dev/null
make V=1 > ../v1.log 2>&1
grep -E "^ *(OBJTREE=|RUST_MODFILE=).*rustc" ../v1.log | head -1 > ../rustc.cmd
tr " " "\n" < ../rustc.cmd | grep -v "^$"
