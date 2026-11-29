// SPDX-License-Identifier: GPL-2.0
/*
 * rlog6_c: the C twin of rlog6 (chapter 6), built for chapter 16's speed
 * comparison. Same data flow as the Rust module, step for step: the ring
 * lives in a reference-counted struct that every open file holds, each file
 * has counters protected by the ring's mutex, a write builds its record on
 * the stack before taking the lock, and a read formats under the lock and
 * copies to user space after unlocking. Same read_iter/write_iter entry
 * points as the Rust misc device.
 */
#include <linux/fs.h>
#include <linux/kref.h>
#include <linux/miscdevice.h>
#include <linux/module.h>
#include <linux/mutex.h>
#include <linux/sched.h>
#include <linux/seq_file.h>
#include <linux/slab.h>
#include <linux/timekeeping.h>
#include <linux/uio.h>

#define RLOG_RECORDS 128
#define RLOG_MAX_PAYLOAD 256
#define RLOG_LINE_MAX (64 + RLOG_MAX_PAYLOAD)

struct rlog_record {
	u64 seq;
	s64 time_ns;
	pid_t pid;
	u16 len;
	u8 data[RLOG_MAX_PAYLOAD];
};

struct rlog_ring {
	struct rlog_record *slots;
	u64 next, oldest, overwritten;
};

/* Everything the open files share, like rlog6's Arc<Shared>. */
struct rlog_shared {
	struct kref ref;
	struct mutex lock;	/* protects ring and every file's stats */
	struct rlog_ring ring;
};

struct rlog_file {
	struct rlog_shared *shared;
	u64 writes, reads, lost;	/* under shared->lock */
};

static DEFINE_MUTEX(rlog_device_lock);
static struct rlog_shared *rlog_device;	/* under rlog_device_lock */

static void rlog_shared_free(struct kref *ref)
{
	struct rlog_shared *s = container_of(ref, struct rlog_shared, ref);

	kvfree(s->ring.slots);
	kfree(s);
}

static void ring_push(struct rlog_ring *ring, const struct rlog_record *rec)
{
	if (ring->next - ring->oldest == RLOG_RECORDS) {
		ring->oldest++;
		ring->overwritten++;
	}
	ring->slots[ring->next % RLOG_RECORDS] = *rec;
	ring->slots[ring->next % RLOG_RECORDS].seq = ring->next;
	ring->next++;
}

static size_t rlog_format(const struct rlog_record *r, char *out)
{
	int n = scnprintf(out, RLOG_LINE_MAX, "%llu %lld.%09lld %d ",
			  r->seq, r->time_ns / NSEC_PER_SEC,
			  r->time_ns % NSEC_PER_SEC, r->pid);

	memcpy(out + n, r->data, r->len);
	out[n + r->len] = '\n';
	return n + r->len + 1;
}

static int rlog_open(struct inode *inode, struct file *file)
{
	struct rlog_file *f = kzalloc(sizeof(*f), GFP_KERNEL);

	if (!f)
		return -ENOMEM;
	mutex_lock(&rlog_device_lock);
	if (!rlog_device) {
		mutex_unlock(&rlog_device_lock);
		kfree(f);
		return -ENODEV;
	}
	kref_get(&rlog_device->ref);
	f->shared = rlog_device;
	mutex_unlock(&rlog_device_lock);
	file->private_data = f;
	return 0;
}

static int rlog_release(struct inode *inode, struct file *file)
{
	struct rlog_file *f = file->private_data;

	kref_put(&f->shared->ref, rlog_shared_free);
	kfree(f);
	return 0;
}

static ssize_t rlog_write_iter(struct kiocb *iocb, struct iov_iter *from)
{
	struct rlog_file *f = iocb->ki_filp->private_data;
	size_t len = iov_iter_count(from);
	u8 buf[RLOG_MAX_PAYLOAD + 1];
	struct rlog_record rec = {};
	size_t plen = len;

	if (len == 0)
		return 0;
	if (len > RLOG_MAX_PAYLOAD + 1)
		return -EINVAL;
	/* Copy and build the record before taking the lock. */
	if (copy_from_iter(buf, len, from) != len)
		return -EFAULT;
	if (buf[plen - 1] == '\n')
		plen--;
	if (plen > RLOG_MAX_PAYLOAD)
		return -EINVAL;
	rec.pid = task_tgid_vnr(current);
	rec.time_ns = ktime_get_real_ns();
	rec.len = plen;
	memcpy(rec.data, buf, plen);

	mutex_lock(&f->shared->lock);
	ring_push(&f->shared->ring, &rec);
	f->writes++;
	mutex_unlock(&f->shared->lock);
	return len;
}

static ssize_t rlog_read_iter(struct kiocb *iocb, struct iov_iter *to)
{
	struct rlog_file *f = iocb->ki_filp->private_data;
	struct rlog_ring *ring = &f->shared->ring;
	char line[RLOG_LINE_MAX];
	size_t n;

	mutex_lock(&f->shared->lock);
	if (ring->oldest == ring->next) {
		mutex_unlock(&f->shared->lock);
		return 0;
	}
	n = rlog_format(&ring->slots[ring->oldest % RLOG_RECORDS], line);
	if (iov_iter_count(to) < n) {
		mutex_unlock(&f->shared->lock);
		return -EINVAL;
	}
	ring->oldest++;
	f->reads++;
	mutex_unlock(&f->shared->lock);
	/* The record is already out of the ring, as in rlog6. */
	if (copy_to_iter(line, n, to) != n) {
		mutex_lock(&f->shared->lock);
		f->lost++;
		mutex_unlock(&f->shared->lock);
		return -EFAULT;
	}
	return n;
}

static void rlog_show_fdinfo(struct seq_file *m, struct file *file)
{
	struct rlog_file *f = file->private_data;

	mutex_lock(&f->shared->lock);
	seq_printf(m, "rlog_writes:\t%llu\nrlog_reads:\t%llu\n"
		   "rlog_lost:\t%llu\n", f->writes, f->reads, f->lost);
	mutex_unlock(&f->shared->lock);
}

static const struct file_operations rlog_fops = {
	.owner = THIS_MODULE,
	.open = rlog_open,
	.release = rlog_release,
	.read_iter = rlog_read_iter,
	.write_iter = rlog_write_iter,
	.show_fdinfo = rlog_show_fdinfo,
};

static struct miscdevice rlog_dev = {
	.minor = MISC_DYNAMIC_MINOR,
	.name = "rlog",
	.fops = &rlog_fops,
};

static int __init rlog_init(void)
{
	struct rlog_shared *s = kzalloc(sizeof(*s), GFP_KERNEL);
	int ret;

	if (!s)
		return -ENOMEM;
	s->ring.slots = kvcalloc(RLOG_RECORDS, sizeof(*s->ring.slots),
				 GFP_KERNEL);
	if (!s->ring.slots) {
		kfree(s);
		return -ENOMEM;
	}
	kref_init(&s->ref);
	mutex_init(&s->lock);
	rlog_device = s;
	ret = misc_register(&rlog_dev);
	if (ret) {
		rlog_device = NULL;
		kref_put(&s->ref, rlog_shared_free);
		return ret;
	}
	pr_info("rlog6_c: loaded, ring lock: mutex\n");
	return 0;
}

static void __exit rlog_exit(void)
{
	struct rlog_shared *s;

	misc_deregister(&rlog_dev);
	mutex_lock(&rlog_device_lock);
	s = rlog_device;
	rlog_device = NULL;
	mutex_unlock(&rlog_device_lock);
	mutex_lock(&s->lock);
	pr_info("rlog6_c: unloading: %llu written, %llu overwritten\n",
		s->ring.next, s->ring.overwritten);
	mutex_unlock(&s->lock);
	kref_put(&s->ref, rlog_shared_free);
}

module_init(rlog_init);
module_exit(rlog_exit);
MODULE_DESCRIPTION("rlog v2 in C, for chapter 16's comparison");
MODULE_LICENSE("GPL");
