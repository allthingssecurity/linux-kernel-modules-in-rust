#!/bin/sh
# Runs inside a guest booted with MEM=4G: show where RAM is, then run
# step 5, whose 28-bit DMA mask must keep the buffer below 256 MiB.
# On the host: MEM=4G ./vng-edu.sh ./dma4g.sh
cd "$(dirname "$0")"
grep MemTotal /proc/meminfo
sudo grep "System RAM" /proc/iomem
./guest.sh 5 | grep -E "^== step|dma:|failed"
