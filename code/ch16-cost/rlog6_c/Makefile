KDIR ?= /lib/modules/$(shell uname -r)/build
# Ubuntu built this kernel with x86_64-linux-gnu-gcc-13; naming the same
# compiler silences Kbuild's "compiler differs" warning.
CC := x86_64-linux-gnu-gcc-13
all:
	$(MAKE) -C $(KDIR) M=$(CURDIR) CC=$(CC) modules
clean:
	$(MAKE) -C $(KDIR) M=$(CURDIR) clean
