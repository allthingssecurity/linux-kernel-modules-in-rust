#!/bin/sh
# Boot chapter 14's test kernel in virtme-ng (2 vCPUs, 4 GiB) and run one
# of this chapter's scripts inside it as root. The guest sees this folder.
# Usage: ./knest.sh 'command'
KDIR=${KDIR:-$HOME/kernel/linux-7.0}
HERE=$(cd "$(dirname "$0")" && pwd)
cd "$KDIR" || exit 1
exec vng --user root --cpus 2 --memory 4G --cwd "$HERE" \
    --exec "KDIR=$KDIR $1"
