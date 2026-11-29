// SPDX-License-Identifier: GPL-2.0
/* Chapter 4: in C, init returns a plain int, and any int compiles. */
#define pr_fmt(fmt) KBUILD_MODNAME ": " fmt

#include <linux/module.h>
#include <linux/moduleparam.h>

static int ret;
module_param(ret, int, 0444);
MODULE_PARM_DESC(ret, "Value init returns, as is");

static int __init ch04_errno_c_init(void)
{
	pr_info("init returns %d\n", ret);
	return ret;
}

static void __exit ch04_errno_c_exit(void)
{
}

module_init(ch04_errno_c_init);
module_exit(ch04_errno_c_exit);
MODULE_DESCRIPTION("Returns whatever init is told to");
MODULE_LICENSE("GPL");
