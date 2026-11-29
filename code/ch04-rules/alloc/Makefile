KDIR ?= /lib/modules/$(shell uname -r)/build
# The kernel was built with rustc 1.91. Ubuntu's rustc-1.91 packages put that
# compiler and its rustfmt and clippy in one folder; bindgen is versioned.
RUSTBIN := /usr/lib/rust-1.91/bin
RUST_TOOLS := RUSTC=$(RUSTBIN)/rustc RUSTFMT=$(RUSTBIN)/rustfmt \
	CLIPPY_DRIVER=$(RUSTBIN)/clippy-driver BINDGEN=bindgen-0.65
# The module's .mod.c glue is C: use the gcc the kernel was built with.
CC := x86_64-linux-gnu-gcc-13
all:
	$(MAKE) -C $(KDIR) M=$(CURDIR) $(RUST_TOOLS) CC=$(CC) modules
clean:
	$(MAKE) -C $(KDIR) M=$(CURDIR) clean
