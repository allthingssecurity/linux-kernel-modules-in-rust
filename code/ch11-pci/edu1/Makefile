# Build against the kernel we run (a kmod VM), or name another with KVER=:
# knest1 runs Google's -gcp kernel and builds for 7.0.0-44-generic.
KVER ?= $(shell uname -r)
KDIR ?= /lib/modules/$(KVER)/build
# The kernel was built with rustc 1.91. Ubuntu's rustc-1.91 packages put that
# compiler and its rustfmt and clippy in one folder; bindgen is versioned.
RUSTBIN := /usr/lib/rust-1.91/bin
RUST_TOOLS := RUSTC=$(RUSTBIN)/rustc RUSTFMT=$(RUSTBIN)/rustfmt \
	CLIPPY_DRIVER=$(RUSTBIN)/clippy-driver BINDGEN=bindgen-0.65
all:
	$(MAKE) -C $(KDIR) M=$(CURDIR) $(RUST_TOOLS) modules
clean:
	$(MAKE) -C $(KDIR) M=$(CURDIR) clean
