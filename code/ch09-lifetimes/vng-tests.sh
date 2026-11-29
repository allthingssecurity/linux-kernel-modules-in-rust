#!/bin/sh
# On knest1: every test of chapter 9 that can oops, each in its own vng
# boot, with the guest console. Writes results/raw-style files to ~/out.
cd "$(dirname "$0")"
mkdir -p ~/out
V() {
  VERBOSE=1 ./vng-all.sh "$@" |
    awk '/starting script/{p=1} /Linux version/{p=0} p'
}
V open-read open-close sleeper > ~/out/misc.txt 2>&1
V fixed modget > ~/out/fixed.txt 2>&1
V debugfs "debugfs rlog/rlog9.ko" sysfs > ~/out/debugfs-sysfs.txt 2>&1
V "work 0 0" "work 1 0" "work 0 1" "work 1 1" > ~/out/work.txt 2>&1
echo done
