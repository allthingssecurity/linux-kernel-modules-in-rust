// SPDX-License-Identifier: GPL-2.0
//! ch09_work: a work item that is still queued, or still running, when the
//! module unloads. The work function is code in this module.
//!   mode=0: the work runs at once and sleeps 3 s inside its function.
//!   mode=1: the work is queued with a 3 s delay and has not run yet.
//!   fix=1:  the module's drop waits for the work before the module goes.

use core::ptr;
use kernel::{
    bindings,
    prelude::*,
    sync::Arc,
    time::{delay::fsleep, msecs_to_jiffies, Delta},
    workqueue::{self, impl_has_delayed_work, new_delayed_work, DelayedWork},
};

module! {
    type: WorkMod,
    name: "ch09_work",
    authors: ["kmod-book"],
    description: "work queued across module unload",
    license: "GPL",
    params: {
        mode: u32 {
            default: 0,
            description: "0: running at unload, 1: pending at unload",
        },
        fix: u32 {
            default: 0,
            description: "1: wait for the work in drop",
        },
    },
}

#[pin_data]
struct Job {
    sleep_ms: i64,
    #[pin]
    work: DelayedWork<Job>,
}

impl_has_delayed_work! {
    impl HasDelayedWork<Self> for Job { self.work }
}

impl workqueue::WorkItem for Job {
    type Pointer = Arc<Job>;

    fn run(this: Arc<Job>) {
        pr_info!("work: started, sleeping {} ms\n", this.sleep_ms);
        fsleep(Delta::from_millis(this.sleep_ms));
        pr_info!("work: done\n");
    }
}

struct WorkMod {
    job: Arc<Job>,
}

impl kernel::Module for WorkMod {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let pending = *module_parameters::mode.value() == 1;
        let job = Arc::pin_init(
            pin_init!(Job {
                sleep_ms: if pending { 0 } else { 3000 },
                work <- new_delayed_work!("ch09_work"),
            }),
            GFP_KERNEL,
        )?;
        let delay = msecs_to_jiffies(if pending { 3000 } else { 0 });
        // The queue holds its own Arc until the work has run.
        let _ = workqueue::system().enqueue_delayed(job.clone(), delay);
        pr_info!("loaded: work queued, delay {} jiffies\n", delay);
        Ok(WorkMod { job })
    }
}

impl Drop for WorkMod {
    fn drop(&mut self) {
        if *module_parameters::fix.value() == 0 {
            pr_info!("unloading without waiting for the work\n");
            return;
        }
        pr_info!("unloading: flushing the work first\n");
        // `DelayedWork` is `repr(transparent)` over the C delayed_work.
        let dwork = ptr::from_ref(&self.job.work)
            .cast_mut()
            .cast::<bindings::delayed_work>();
        // SAFETY: `self.job` keeps the work item alive across the call.
        // flush_delayed_work starts a pending timer's work now and waits
        // until the work function has returned, so no code of this module
        // runs on the work's behalf after it.
        unsafe { bindings::flush_delayed_work(dwork) };
        pr_info!("unloading: the work has finished\n");
    }
}
