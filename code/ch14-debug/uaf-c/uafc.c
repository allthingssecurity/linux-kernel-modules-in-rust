// SPDX-License-Identifier: GPL-2.0
/*
 * uafc: a misc device with a real use-after-free. Every open file shares
 * one buffer, and closing any file frees it, so a read on another file
 * that is still open touches freed memory (chapters 1 and 14).
 */
#include <linux/fs.h>
#include <linux/miscdevice.h>
#include <linux/module.h>
#include <linux/slab.h>

struct uafc_buf {
	size_t len;
	char data[64];
};

static struct uafc_buf *shared;	/* one buffer for all open files */

static int uafc_open(struct inode *inode, struct file *file)
{
	if (!shared) {
		shared = kzalloc(sizeof(*shared), GFP_KERNEL);
		if (!shared)
			return -ENOMEM;
		shared->len = scnprintf(shared->data, sizeof(shared->data),
					"hello from uafc\n");
	}
	file->private_data = shared;
	return 0;
}

static int uafc_release(struct inode *inode, struct file *file)
{
	/* BUG: other open files still point at this buffer. */
	kfree(file->private_data);
	shared = NULL;
	return 0;
}

static ssize_t uafc_read(struct file *file, char __user *ubuf,
			 size_t count, loff_t *ppos)
{
	struct uafc_buf *b = file->private_data;

	return simple_read_from_buffer(ubuf, count, ppos, b->data, b->len);
}

static const struct file_operations uafc_fops = {
	.owner = THIS_MODULE,
	.open = uafc_open,
	.release = uafc_release,
	.read = uafc_read,
};

static struct miscdevice uafc_dev = {
	.minor = MISC_DYNAMIC_MINOR,
	.name = "uafc",
	.fops = &uafc_fops,
};

module_misc_device(uafc_dev);
MODULE_DESCRIPTION("use-after-free on close versus read");
MODULE_LICENSE("GPL");
