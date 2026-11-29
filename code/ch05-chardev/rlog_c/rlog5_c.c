// SPDX-License-Identifier: GPL-2.0
/*
 * rlog5_c: the C twin of rlog5. Same ring, same record format, same
 * /dev/rlog, with the classic file_operations read and write.
 */
#include <linux/fs.h>
#include <linux/miscdevice.h>
#include <linux/module.h>
#include <linux/mutex.h>
#include <linux/sched.h>
#include <linux/slab.h>
#include <linux/timekeeping.h>
#include <linux/uaccess.h>

#define RLOG_RECORDS 128
#define RLOG_MAX_PAYLOAD 256
#define RLOG_LINE_MAX (64 + RLOG_MAX_PAYLOAD)

struct rlog_record {
	u64 seq;
	s64 time_ns;
	pid_t pid;
	u16 len;
	char data[RLOG_MAX_PAYLOAD];
};

static struct rlog_record *slots;
static u64 next_seq, oldest, overwritten;
static DEFINE_MUTEX(rlog_lock);

static bool wrong_efault;
module_param(wrong_efault, bool, 0444);
MODULE_PARM_DESC(wrong_efault, "return copy_to_user's result (a bug)");

static int rlog_format(const struct rlog_record *r, char *out)
{
	int n = scnprintf(out, RLOG_LINE_MAX, "%llu %lld.%09lld %d ",
			  r->seq, r->time_ns / NSEC_PER_SEC,
			  r->time_ns % NSEC_PER_SEC, r->pid);

	memcpy(out + n, r->data, r->len);
	out[n + r->len] = '\n';
	return n + r->len + 1;
}

static ssize_t rlog_write(struct file *file, const char __user *buf,
			  size_t count, loff_t *pos)
{
	char kbuf[RLOG_MAX_PAYLOAD + 1];
	struct rlog_record *r;
	size_t len = count;

	if (count == 0)
		return 0;
	if (count > RLOG_MAX_PAYLOAD + 1)
		return -EINVAL;
	if (copy_from_user(kbuf, buf, count))
		return -EFAULT;
	if (kbuf[len - 1] == '\n')
		len--;
	if (len > RLOG_MAX_PAYLOAD)
		return -EINVAL;

	mutex_lock(&rlog_lock);
	if (next_seq - oldest == RLOG_RECORDS) {
		oldest++;
		overwritten++;
	}
	r = &slots[next_seq % RLOG_RECORDS];
	r->seq = next_seq++;
	r->time_ns = ktime_get_real_ns();
	r->pid = task_tgid_vnr(current);
	r->len = len;
	memcpy(r->data, kbuf, len);
	mutex_unlock(&rlog_lock);
	return count;
}

static ssize_t rlog_read(struct file *file, char __user *buf,
			 size_t count, loff_t *pos)
{
	char line[RLOG_LINE_MAX];
	unsigned long left;
	ssize_t ret;
	int n;

	mutex_lock(&rlog_lock);
	if (oldest == next_seq) {
		ret = 0;
		goto out;
	}
	n = rlog_format(&slots[oldest % RLOG_RECORDS], line);
	if (count < n) {
		ret = -EINVAL;
		goto out;
	}
	/* copy_to_user returns the number of bytes it could NOT copy. */
	left = copy_to_user(buf, line, n);
	if (left) {
		ret = wrong_efault ? left : -EFAULT;
		if (wrong_efault)
			oldest++;
		goto out;
	}
	oldest++;
	ret = n;
out:
	mutex_unlock(&rlog_lock);
	return ret;
}

static const struct file_operations rlog_fops = {
	.owner = THIS_MODULE,
	.read = rlog_read,
	.write = rlog_write,
};

static struct miscdevice rlog_dev = {
	.minor = MISC_DYNAMIC_MINOR,
	.name = "rlog",
	.fops = &rlog_fops,
};

static int __init rlog_init(void)
{
	int ret;

	slots = kvcalloc(RLOG_RECORDS, sizeof(*slots), GFP_KERNEL);
	if (!slots)
		return -ENOMEM;
	ret = misc_register(&rlog_dev);
	if (ret) {
		kvfree(slots);
		return ret;
	}
	pr_info("rlog5_c: loaded, %d records of %d bytes\n",
		RLOG_RECORDS, RLOG_MAX_PAYLOAD);
	return 0;
}

static void __exit rlog_exit(void)
{
	misc_deregister(&rlog_dev);
	pr_info("rlog5_c: unloading: %llu written, %llu overwritten\n",
		next_seq, overwritten);
	kvfree(slots);
}

module_init(rlog_init);
module_exit(rlog_exit);
MODULE_DESCRIPTION("rlog v1 in C, for comparison");
MODULE_LICENSE("GPL");
