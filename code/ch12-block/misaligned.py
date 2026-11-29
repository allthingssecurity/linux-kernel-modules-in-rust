#!/usr/bin/env python3
# O_DIRECT writes and reads from buffers that start 512 bytes into a page,
# so every 4 KiB block straddles two pages of user memory. This drives the
# path in rblk's transfer() where one bvec piece spans a page boundary.
import mmap, os, sys
dev = sys.argv[1]
fd = os.open(dev, os.O_RDWR | os.O_DIRECT)
buf = mmap.mmap(-1, 1 << 20)
mv = memoryview(buf)
bad = 0
for i in range(64):
    n = 4096 * (1 + i % 16)            # 4 KiB .. 64 KiB
    off = 4096 * 257 * i
    pat = bytes([(i * 7 + j) & 0xFF for j in range(256)]) * (n // 256)
    w = mv[512:512 + n]
    w[:] = pat
    assert os.pwritev(fd, [w], off) == n
    r = mv[4096 + 512:4096 + 512 + n]
    r[:] = b"\0" * n
    assert os.preadv(fd, [r], off) == n
    bad += bytes(r) != pat
print(f"misaligned O_DIRECT: 64 writes+reads, {bad} mismatches")
os.close(fd)
