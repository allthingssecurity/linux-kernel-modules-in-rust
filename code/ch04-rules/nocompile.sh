#!/bin/sh
# Two pieces of code the compiler must refuse: moving a pinned Mutex
# (BAD=y) and a comparison inside pr_info! (EQ=y).
cd "$(dirname "$0")"
make -s -C pin clean; make -s -C pin BAD=y 2>&1 | grep -v -E "^make" || true
make -s -C cstr clean; make -s -C cstr EQ=y 2>&1 | grep -v -E "^make" || true
make -s -C pin clean; make -s -C cstr clean
