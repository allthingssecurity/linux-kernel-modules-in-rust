# Attach to QEMU's gdb stub after uafc_arc is loaded, load the symbols
# of vmlinux and of the loaded modules, and stop in uafc_arc's read_iter.
set pagination off
set confirm off
set breakpoint pending on
target remote :1234
# No path argument: 7.0's lx-symbols crashes on one (fixed in 7.1 by
# commit 8e4513303b87). Without one it searches the current directory.
# Its automatic reload on module load fails on this kernel (do_init_module's
# `mod` is optimised out), so gdb.sh attaches after insmod instead.
lx-symbols
break uafc_arc.rs:62
continue
bt 3
info locals
print buf
print *buf.ptr.pointer
print (*buf.ptr.pointer).data.len
print/c (*buf.ptr.pointer).data.data[0]@19
continue
