#!/bin/sh
# Inside the test kernel. KUnit ran every built-in suite at boot, the
# kernel crate's doctests among them; show their results.
K=${KDIR:?}
dmesg > /tmp/boot.log
grep -E "Subtest: rust|# rust_doctest_kernel_(alloc|sync_arc)|ok [0-9]+ rust" \
  /tmp/boot.log
python3 "$K/tools/testing/kunit/kunit.py" parse /tmp/boot.log | tail -12
