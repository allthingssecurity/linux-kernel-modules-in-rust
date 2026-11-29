// SPDX-License-Identifier: GPL-2.0
/*
 * C helpers for module_notifier.rs. The kernel's own Rust helpers live in
 * rust/helpers/ and are built into the kernel image; an out-of-tree
 * module cannot add to them, so it brings its own, like this one.
 */
#include <linux/notifier.h>

int modwatch_notifier_from_errno(int err);

int modwatch_notifier_from_errno(int err)
{
	return notifier_from_errno(err);
}
