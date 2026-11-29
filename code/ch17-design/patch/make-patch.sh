#!/bin/sh
# Turn the edited files in files/ into one commit on the ch17-debugfs-owner
# branch of ~/src/ch17-master, then write it out with git format-patch.
# Nothing is sent anywhere.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
WT=$HOME/src/ch17-master
BASE=$(cat "$HOME/src/ch17-master.txt")
RUSTFMT=/usr/lib/rust-1.91/bin/rustfmt
cd "$WT"
git reset -q --hard "$BASE"
cp -r "$HERE/files/." .
# the kernel's own rustfmt settings (.rustfmt.toml in the tree root)
$RUSTFMT --edition 2021 --config-path .rustfmt.toml \
  rust/kernel/debugfs/file_ops.rs rust/kernel/debugfs/entry.rs
# A placeholder identity. There is no Signed-off-by: only the person who
# sends a patch can certify the DCO, so that line is added by hand.
export GIT_AUTHOR_NAME="A. Reader" GIT_AUTHOR_EMAIL=a.reader@example.org
export GIT_COMMITTER_NAME="$GIT_AUTHOR_NAME" GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"
git commit -q -a -F "$HERE/commit-msg.txt"
git notes add -f -F "$HERE/notes.txt" HEAD
rm -f "$HERE"/out/*.patch; mkdir -p "$HERE/out"
git format-patch -q --rfc --notes --base="$BASE" -o "$HERE/out" -1 HEAD
ls "$HERE/out"
git show --stat --format='%h %s' HEAD | tail -4
