// SPDX-License-Identifier: GPL-2.0
/*
 * ch16_cross_c: the C twin of ch16_cross. The same four loops, where the
 * compiler sees refcount_inc() and spin_lock()'s wrapper as inline code and
 * calls mutex_lock(), _raw_spin_lock() and _raw_spin_unlock() directly.
 */
#include <linux/ktime.h>
#include <linux/module.h>
#include <linux/mutex.h>
#include <linux/refcount.h>
#include <linux/slab.h>
#include <linux/spinlock.h>

#define ROUNDS 10000000LL

struct locks {
	spinlock_t spin;
	struct mutex mutex;
	u64 spun, locked;
	refcount_t rc;
};

static s64 ps_per_round(ktime_t t)
{
	return ktime_to_ns(ktime_sub(ktime_get(), t)) * 1000 / ROUNDS;
}

static int __init cross_init(void)
{
	struct locks *l = kzalloc(sizeof(*l), GFP_KERNEL);
	s64 empty, inc, sl, ml;
	ktime_t t;
	long long i;

	if (!l)
		return -ENOMEM;
	spin_lock_init(&l->spin);
	mutex_init(&l->mutex);
	refcount_set(&l->rc, 1);

	t = ktime_get();
	for (i = 0; i < ROUNDS; i++)
		barrier();	/* keeps the empty loop */
	empty = ps_per_round(t);
	t = ktime_get();
	for (i = 0; i < ROUNDS; i++)
		refcount_inc(&l->rc);
	inc = ps_per_round(t);
	t = ktime_get();
	for (i = 0; i < ROUNDS; i++) {
		spin_lock(&l->spin);
		l->spun++;
		spin_unlock(&l->spin);
	}
	sl = ps_per_round(t);
	t = ktime_get();
	for (i = 0; i < ROUNDS; i++) {
		mutex_lock(&l->mutex);
		l->locked++;
		mutex_unlock(&l->mutex);
	}
	ml = ps_per_round(t);
	pr_info("ch16_cross_c: ps/round: empty %lld refcount_inc %lld "
		"spin %lld mutex %lld\n", empty, inc, sl, ml);
	pr_info("ch16_cross_c: check: spin %llu mutex %llu\n",
		l->spun, l->locked);
	kfree(l);
	return 0;
}

static void __exit cross_exit(void)
{
}

module_init(cross_init);
module_exit(cross_exit);
MODULE_DESCRIPTION("C twin of ch16_cross");
MODULE_LICENSE("GPL");
