#!/bin/sh
# Three reads of uafc_arc, for bpftrace -c (which splits its argument on
# spaces, so a quoted shell loop does not survive).
for i in 1 2 3; do cat /dev/uafc_arc > /dev/null; done
