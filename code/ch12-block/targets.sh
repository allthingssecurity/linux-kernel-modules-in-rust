# Shared by bench.sh, perf.sh and knest.sh: load one target with 1 GiB, no I/O
# scheduler, every page written once. Sets DEV.
NB="nr_devices=1 gb=1 bs=4096 irqmode=0 submit_queues=1 hw_queue_depth=256"
RN=/sys/kernel/config/rnull/rnull0
unload() {
    if [ -d $RN ]; then
        echo 0 | sudo tee $RN/power >/dev/null; sudo rmdir $RN
    fi
    for m in rblk null_blk brd rnull_mod; do
        ! lsmod | grep -q "^$m " || sudo rmmod $m
    done
}
setup() {
    unload
    case $1 in
    rblk) sudo insmod rblk/rblk.ko size_mib=1024; DEV=/dev/rblk0 ;;
    rblk-nocopy) sudo insmod rblk/rblk.ko size_mib=1024 copy=0
        DEV=/dev/rblk0 ;;
    nullblk) sudo modprobe null_blk $NB memory_backed=1; DEV=/dev/nullb0 ;;
    nullblk-nomem) sudo modprobe null_blk $NB memory_backed=0
        DEV=/dev/nullb0 ;;
    brd) sudo modprobe brd rd_nr=1 rd_size=1048576; DEV=/dev/ram0 ;;
    rnull) # the kernel's Rust null_blk (only in our test kernel)
        sudo modprobe rnull_mod; sudo mkdir $RN
        for kv in blocksize=4096 size=1024 irqmode=0 power=1; do
            echo ${kv#*=} | sudo tee $RN/${kv%=*} >/dev/null
        done
        DEV=/dev/rnull0 ;;
    *) echo "unknown target $1" >&2; return 1 ;;
    esac
    udevadm settle
    S=/sys/block/${DEV#/dev/}/queue/scheduler
    # brd is bio-based: no blk-mq queue, so no scheduler file at all.
    if [ -f $S ]; then echo none | sudo tee $S >/dev/null; fi
    sudo fio --name=fill --filename=$DEV --rw=write --bs=1M --direct=1 \
        --size=1G --output=/dev/null
}
