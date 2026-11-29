// SPDX-License-Identifier: GPL-2.0
/* Chapter 3: the C twin of ch03_hello, line for line. */
#define pr_fmt(fmt) KBUILD_MODNAME ": " fmt

#include <linux/module.h>
#include <linux/moduleparam.h>
#include <linux/printk.h>

static unsigned int repeat = 1;
module_param(repeat, uint, 0444);
MODULE_PARM_DESC(repeat, "How many times to say hello (at most 5)");

/* C modules keep their state in globals. */
static unsigned int said;

static int __init ch03_hello_c_init(void)
{
	unsigned int i;

	/* A parameter comes from whoever loads us: check it before use. */
	if (repeat > 5) {
		pr_err("repeat=%u is too many\n", repeat);
		return -EINVAL;
	}
	for (i = 1; i <= repeat; i++)
		pr_info("hello %u of %u\n", i, repeat);
	said = repeat;
	return 0;
}

static void __exit ch03_hello_c_exit(void)
{
	pr_info("goodbye after %u hellos\n", said);
}

module_init(ch03_hello_c_init);
module_exit(ch03_hello_c_exit);
MODULE_AUTHOR("kmod-book");
MODULE_DESCRIPTION("Says hello a configurable number of times");
MODULE_LICENSE("GPL");
