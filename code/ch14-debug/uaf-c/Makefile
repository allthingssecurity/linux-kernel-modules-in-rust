# Built against the chapter 14 test kernel (code/kernel/build-kernel.sh),
# with the same tools.
KDIR ?= $(HOME)/kernel/linux-7.0
# Ubuntu's rustc-1.91 packages put rustc, rustfmt and clippy in one
# folder; bindgen is versioned. C is clang, as in the kernel (LLVM=1).
RUSTBIN := /usr/lib/rust-1.91/bin
TOOLS := LLVM=1 RUSTC=$(RUSTBIN)/rustc RUSTFMT=$(RUSTBIN)/rustfmt \
	CLIPPY_DRIVER=$(RUSTBIN)/clippy-driver BINDGEN=bindgen-0.65
all:
	$(MAKE) -C $(KDIR) M=$(CURDIR) $(TOOLS) modules
borrow:
	$(MAKE) -C $(KDIR) M=$(CURDIR) $(TOOLS) MODS=uafc_borrow.o modules
clean:
	$(MAKE) -C $(KDIR) M=$(CURDIR) $(TOOLS) clean
