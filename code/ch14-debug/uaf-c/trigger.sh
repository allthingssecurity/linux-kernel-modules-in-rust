#!/bin/sh
# Open the device twice, close the first file, read from the second.
# Usage: ./trigger.sh /dev/uafc   (as root, inside the test kernel)
DEV=${1:-/dev/uafc}
exec 3< "$DEV"		# first file: allocates the shared buffer
exec 4< "$DEV"		# second file: shares it
exec 3<&-		# close the first: frees the buffer
head -c 64 <&4 | od -A d -c	# read the second: use after free
