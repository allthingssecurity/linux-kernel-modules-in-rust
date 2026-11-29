// SPDX-License-Identifier: GPL-2.0
//! A safe abstraction for module notifiers: callbacks that run when any
//! module is loaded or unloaded.
//!
//! C header: [`include/linux/module.h`](srctree/include/linux/module.h)

use core::{marker::PhantomData, ptr::NonNull};
use kernel::{
    bindings,
    error::to_result,
    ffi::{c_int, c_ulong, c_void},
    prelude::*,
    types::Opaque,
};

extern "C" {
    // In notifier_helper.c: `notifier_from_errno()` is a static inline
    // function, so the kernel has no symbol for it that we could call.
    fn modwatch_notifier_from_errno(err: c_int) -> c_int;
}

/// A module that a notification is about.
///
/// # Invariants
///
/// `ptr` points to a valid `struct module` for the lifetime `'a`.
pub(crate) struct Module<'a> {
    ptr: NonNull<bindings::module>,
    _p: PhantomData<&'a bindings::module>,
}

impl Module<'_> {
    /// Returns the module's name, as `lsmod` shows it.
    pub(crate) fn name(&self) -> &CStr {
        // SAFETY: By the type invariant `ptr` is valid for `'a`, which
        // outlives the returned borrow of `self`. `name` is a NUL-terminated
        // array (modpost writes it; the kernel uses it as a C string
        // everywhere) that does not change while the module exists.
        unsafe { CStr::from_char_ptr((*self.ptr.as_ptr()).name.as_ptr()) }
    }
}

/// Handles module notifications. Called in process context; may sleep.
///
/// A handler must not create or drop a [`Registration`] from inside a
/// callback: both take the notifier chain's lock, which the caller holds.
pub(crate) trait Handler: Send + Sync + 'static {
    /// A module was loaded and is about to run its init function.
    /// Returning an error stops it from loading.
    fn coming(&self, _module: &Module<'_>) -> Result {
        Ok(())
    }

    /// A module's init function returned success.
    fn live(&self, _module: &Module<'_>) {}

    /// A module is being removed, or failed to load. This can come without
    /// a `live` (init failed) and, for a module that was already loading
    /// when we registered, without a `coming`.
    fn going(&self, _module: &Module<'_>) {}
}

/// A registered module notifier. Dropping it unregisters the notifier.
///
/// # Invariants
///
/// `nb` is registered with `register_module_notifier()`, with
/// `Self::call` as its callback, from the end of initialisation until
/// `drop`.
#[pin_data(PinnedDrop)]
pub(crate) struct Registration<T: Handler> {
    handler: T,
    #[pin]
    nb: Opaque<bindings::notifier_block>,
}

// SAFETY: Dropping a `Registration` unregisters it, which may be done from
// any thread in process context, and drops `T`, which is `Send`.
unsafe impl<T: Handler> Send for Registration<T> {}
// SAFETY: A `&Registration` gives access to nothing but `&T` (in the
// callback, on any CPU), and `T` is `Sync`.
unsafe impl<T: Handler> Sync for Registration<T> {}

impl<T: Handler> Registration<T> {
    /// Registers `handler` to be called for every module event.
    pub(crate) fn new(handler: T) -> impl PinInit<Self, Error> {
        try_pin_init!(Self {
            // Fields are initialised in this order. `handler` must come
            // first: the callback may run as soon as `nb` is registered.
            handler,
            nb <- Opaque::try_ffi_init(|nb: *mut bindings::notifier_block| {
                // SAFETY: `nb` is valid for writes.
                unsafe {
                    nb.write(bindings::notifier_block {
                        notifier_call: Some(Self::call),
                        next: core::ptr::null_mut(),
                        priority: 0,
                    })
                };
                // SAFETY: `nb` is initialised and pinned, and `handler`,
                // the only other field the callback reads, is initialised
                // already. `nb` is the last field, so no later failure can
                // free the memory while `nb` is registered; after this
                // returns, `PinnedDrop` unregisters `nb` before the memory
                // goes away.
                // INVARIANT: On success `nb` is registered with `call`.
                to_result(unsafe { bindings::register_module_notifier(nb) })
            }),
        })
    }

    /// The callback the module loader calls through the notifier chain.
    ///
    /// # Safety
    ///
    /// `nb` must be the `nb` field of a live `Registration<T>`, and `data`
    /// must point to a `struct module` that stays valid during the call.
    unsafe extern "C" fn call(
        nb: *mut bindings::notifier_block,
        action: c_ulong,
        data: *mut c_void,
    ) -> c_int {
        // SAFETY: By the safety requirements `nb` is the `nb` field of a
        // live `Registration<T>` (`Opaque` is `repr(transparent)`, so the
        // cast is exact), so stepping back to the start of the struct stays
        // inside it, and both fields are initialised (`new` registers `nb`
        // last).
        let this = unsafe {
            &*kernel::container_of!(nb.cast::<Opaque<_>>(), Self, nb)
        };
        let Some(ptr) = NonNull::new(data.cast::<bindings::module>()) else {
            return bindings::NOTIFY_DONE as c_int;
        };
        // INVARIANT: By the safety requirements `ptr` is valid during this
        // call, and `module` does not outlive it.
        let module = Module {
            ptr,
            _p: PhantomData,
        };
        let Ok(action) = u32::try_from(action) else {
            return bindings::NOTIFY_DONE as c_int;
        };
        match action {
            bindings::module_state_MODULE_STATE_COMING => {
                match this.handler.coming(&module) {
                    Ok(()) => bindings::NOTIFY_OK as c_int,
                    // SAFETY: A C function with no preconditions.
                    Err(e) => unsafe {
                        modwatch_notifier_from_errno(e.to_errno())
                    },
                }
            }
            // An error here would stop the chain (NOTIFY_STOP_MASK), and
            // the notifiers after ours would never hear of the event.
            bindings::module_state_MODULE_STATE_LIVE => {
                this.handler.live(&module);
                bindings::NOTIFY_OK as c_int
            }
            bindings::module_state_MODULE_STATE_GOING => {
                this.handler.going(&module);
                bindings::NOTIFY_OK as c_int
            }
            _ => bindings::NOTIFY_DONE as c_int,
        }
    }
}

#[pinned_drop]
impl<T: Handler> PinnedDrop for Registration<T> {
    fn drop(self: Pin<&mut Self>) {
        // SAFETY: By the type invariant `nb` is registered. Unregistering
        // takes the chain's lock for writing, so it waits for callbacks
        // that are running and no new one can start: none uses `self`
        // after this returns.
        unsafe { bindings::unregister_module_notifier(self.nb.get()) };
    }
}
