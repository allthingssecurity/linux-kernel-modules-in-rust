KDIR ?= /lib/modules/$(shell uname -r)/build
# The kernel was built with rustc 1.91. Ubuntu's rustc-1.91 packages put that
# compiler and its rustfmt and clippy in one folder; bindgen is versioned.
RUSTBIN := /usr/lib/rust-1.91/bin
RUST_TOOLS := RUSTC=$(RUSTBIN)/rustc RUSTFMT=$(RUSTBIN)/rustfmt \
	CLIPPY_DRIVER=$(RUSTBIN)/clippy-driver BINDGEN=bindgen-0.65
all:
	$(MAKE) -C $(KDIR) M=$(CURDIR) $(RUST_TOOLS) ATTEMPT=$(ATTEMPT) modules
clean:
	$(MAKE) -C $(KDIR) M=$(CURDIR) clean
