#!/bin/bash
# Size of the real Rust drivers in a kernel tree: files, lines, `unsafe {`
# blocks, `// SAFETY:` comments, lines naming the C `bindings::` directly,
# and C lines next to them. nova-core's gsp/fw files are left out of the
# bindings column: their `bindings::` is nova-core's own module of
# generated GPU firmware structures (gsp/fw/r570_144/bindings.rs).
# Usage: ./count.sh ~/src/linux-7.0 [ASAHI_TREE]
# ASAHI_TREE: a checkout of github.com/AsahiLinux/linux (out of tree driver).
ASAHI=$2
cd "${1:?usage: count.sh KERNEL_TREE [ASAHI_TREE]}" || exit 1
count() {
    local name=$1; shift
    local rs c b
    rs=$(find "$@" -name "*.rs" | sort)
    c=$(find "$@" -name "*.[ch]" | sort)
    b=$(echo "$rs" | grep -v "nova-core/gsp/fw")
    printf "%-14s %5d %7d %7d %7d %8d %7d\n" "$name" \
        "$(echo "$rs" | grep -c .)" \
        "$(cat $rs | wc -l)" \
        "$(cat $rs | grep -c "unsafe {")" \
        "$(cat $rs | grep -c "// SAFETY:")" \
        "$(cat $b | grep -c "bindings::")" \
        "$( [ -n "$c" ] && cat $c | wc -l || echo 0)"
}
printf "%-14s %5s %7s %7s %7s %8s %7s\n" \
    what files lines unsafe SAFETY bindings c_lines
count binder drivers/android/binder
count nova-core drivers/gpu/nova-core
count nova-drm drivers/gpu/drm/nova
count tyr drivers/gpu/drm/tyr
count ax88796b drivers/net/phy/ax88796b_rust.rs
count qt2025 drivers/net/phy/qt2025.rs
count drm_panic_qr drivers/gpu/drm/drm_panic_qr.rs
count rnull drivers/block/rnull
if [ -n "$ASAHI" ]; then
    (cd "$ASAHI" && count asahi-agx drivers/gpu/drm/asahi)
fi
echo "# abstractions they use"
count kernel-crate rust/kernel
count block rust/kernel/block.rs rust/kernel/block
count net-phy rust/kernel/net/phy.rs rust/kernel/net/phy
count list rust/kernel/list.rs rust/kernel/list
count drm rust/kernel/drm
echo "# C, for comparison"
printf "%-14s %s\n" binder.c "$(cat drivers/android/binder.c \
    drivers/android/binder_alloc.[ch] drivers/android/binder_internal.h |
    wc -l) lines (binder.c, binder_alloc.c/.h, binder_internal.h)"
printf "%-14s %s\n" ax88796b.c "$(wc -l < drivers/net/phy/ax88796b.c) lines"
printf "%-14s %s\n" null_blk \
    "$(cat drivers/block/null_blk/*.[ch] | wc -l) lines"
printf "%-14s %s\n" brd.c "$(wc -l < drivers/block/brd.c) lines"
