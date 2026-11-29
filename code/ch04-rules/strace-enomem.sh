#!/bin/sh
# Why does a module that fails with ENOMEM run its init twice? Watch the
# system calls insmod makes.
cd "$(dirname "$0")"
sudo strace -f -e trace=finit_module,init_module insmod errno/ch04_errno.ko \
  err=12 2>&1 | grep -v "^+++"
sudo strace -f -e trace=finit_module,init_module insmod errno/ch04_errno.ko \
  err=16 2>&1 | grep -v "^+++"
