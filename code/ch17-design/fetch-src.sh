#!/bin/sh
# Get what chapter 17 needs from the kernel's git history, next to the sparse
# v7.0 checkout in ~/src/linux-7.0 (shared with other chapters, so we only add
# objects to it and work in a separate worktree, ~/src/ch17-linux).
set -e
SRC=$HOME/src/linux-7.0
WT=$HOME/src/ch17-linux
# The clone comes from chapter 2's src.sh (or chapter 13's get-source.sh).
[ -d "$SRC/.git" ] || sh "$(dirname "$0")/../ch02-lab/src.sh" "$SRC"
cd "$SRC"
# master as of today, one commit deep, blobs fetched on demand. To get the
# master the book used (the base of patch/out/), give the full commit id:
# REV=3dbdc13bd4b313b3d94c0f719378a4641a39db46 (a short id is not fetchable).
git fetch --depth=1 --filter=blob:none origin "${REV:-master}"
git rev-parse FETCH_HEAD > "$HOME/src/ch17-master.txt"
git log -1 --format='%H %cs %s' FETCH_HEAD
if [ ! -d "$WT" ]; then
  git worktree add --detach --no-checkout "$WT" v7.0
  cd "$WT"
  git sparse-checkout set --no-cone /rust/ /scripts/ /Documentation/rust/ \
    /Documentation/process/ /Documentation/dev-tools/checkpatch.rst \
    /MAINTAINERS /Makefile /fs/debugfs/ /include/linux/debugfs.h \
    /samples/rust/ /init/Kconfig /drivers/gpu/nova-core/
  git checkout --detach v7.0
fi
cd "$WT"
git log -1 --format='%h %cs %s'
git sparse-checkout list
