#!/bin/sh
# Boot the chapter 14 test kernel in virtme-ng and run one command in it
# as root, then power off. Run from the tree, vng boots the kernel built
# there and finds its modules. The guest sees the host's files (read-only,
# with a copy-on-write layer), so it can insmod modules built here.
# Usage: ./vm.sh 'command' [extra vng options]
KDIR=${KDIR:-$HOME/kernel/linux-7.0}
CMD=${1:?usage: vm.sh command [vng options]}; shift
cd "$KDIR" || exit 1
exec vng --user root --cpus 2 --memory 2G \
  --cwd "$HOME/code/ch14-debug" "$@" --exec "KDIR=$KDIR $CMD"
