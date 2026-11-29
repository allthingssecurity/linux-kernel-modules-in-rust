#!/bin/sh
# Show what bindgen made of the C declarations modwatch uses. The kernel
# build writes bindings_generated.rs unformatted (one long line) when it
# cannot find `rustfmt`, so format a copy first.
K=${KDIR:-$HOME/kernel/linux-7.0}
RUSTFMT=/usr/lib/rust-1.91/bin/rustfmt
B=/tmp/bindings_formatted.rs
$RUSTFMT --edition 2021 < "$K/rust/bindings/bindings_generated.rs" > $B
wc -l "$K/rust/bindings/bindings_generated.rs" $B
for pat in 'pub struct notifier_block {' 'pub type notifier_fn_t' \
    'pub fn register_module_notifier' 'pub const NOTIFY_DONE' \
    'pub const module_state_MODULE_STATE_LIVE' 'pub struct module {'; do
  echo "== $pat"
  n=$(grep -n -F "$pat" $B | head -1 | cut -d: -f1)
  # From two lines before the match (attributes) to the end of the item.
  awk -v n="$n" 'NR >= n - 2 && NR <= n + 8 {
    print NR ": " $0
    if (NR >= n && ($0 ~ /^}/ || $0 ~ /^>;/ || $0 ~ /;$/ && NR > n + 2)) exit
  }' $B
done
echo "== static inline functions bindgen cannot see"
grep -c . "$K/rust/helpers/"*.c | awk -F: '{n++} END {print n " helper files"}'
grep -o 'pub fn [a-z_]*' "$K/rust/bindings/bindings_helpers_generated.rs" |
  wc -l
grep -n -B1 -A4 'rust_helper_refcount_inc\b' "$K/rust/helpers/refcount.c"
grep -o 'pub fn refcount_inc *([^)]*)' \
  "$K/rust/bindings/bindings_helpers_generated.rs"
