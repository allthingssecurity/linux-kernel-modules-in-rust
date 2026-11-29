// SPDX-License-Identifier: GPL-2.0
//! A safe abstraction for module notifiers: a callback that runs when any
//! module is loaded or unloaded.
//!
//! This is the FIRST version, with only what the compiler rejected fixed
//! (`to_result` import, `container_of!` on the `Opaque` field, `pub(crate)`);
//! see original/ for it as written and
//! ../modwatch/module_notifier.rs for the reviewed version.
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
    // function, so the kernel exports no symbol for it.
    fn modwatch_notifier_from_errno(err: c_int) -> c_int;
}

/// What is happening to a module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// Loaded, about to run its init function. A handler can veto it.
    Coming,
    /// Its init function returned success.
    Live,
    /// Being removed, or its init function failed.
    Going,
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
    /// The module's name, as `lsmod` shows it.
    pub(crate) fn name(&self) -> &CStr {
        // SAFETY: By the type invariant `ptr` is valid, and `name` is a
        // NUL-terminated array that does not change while it is loaded.
        unsafe { CStr::from_char_ptr((*self.ptr.as_ptr()).name.as_ptr()) }
    }
}

/// Handles module notifications.
pub(crate) trait Handler: Sync {
    /// Called for every module event. Returning an error for
    /// [`Event::Coming`] stops the module from loading; for the other
    /// events the kernel ignores the result.
    fn notify(&self, event: Event, module: &Module<'_>) -> Result;
}

/// A registered module notifier. Dropping it unregisters the notifier.
///
/// # Invariants
///
/// `nb` is registered with `register_module_notifier()` for the whole
/// lifetime of the registration, and its callback is `Self::call`.
#[pin_data(PinnedDrop)]
pub(crate) struct Registration<T: Handler> {
    #[pin]
    nb: Opaque<bindings::notifier_block>,
    handler: T,
}

// SAFETY: Unregistering may happen on any thread, and `T: Handler` is
// `Sync`, so callbacks on other CPUs may share it.
unsafe impl<T: Handler + Send> Send for Registration<T> {}
// SAFETY: `&Registration` gives no access except the callback's `&T`.
unsafe impl<T: Handler> Sync for Registration<T> {}

impl<T: Handler> Registration<T> {
    /// Registers `handler` to be called for every module event.
    pub(crate) fn new(handler: T) -> impl PinInit<Self, Error> {
        try_pin_init!(Self {
            nb <- Opaque::try_ffi_init(|nb: *mut bindings::notifier_block| {
                // SAFETY: `nb` is valid for writes.
                unsafe {
                    nb.write(bindings::notifier_block {
                        notifier_call: Some(Self::call),
                        next: core::ptr::null_mut(),
                        priority: 0,
                    })
                };
                // SAFETY: `nb` is initialised and pinned; `PinnedDrop`
                // unregisters it before the memory goes away.
                to_result(unsafe { bindings::register_module_notifier(nb) })
            }),
            handler,
        })
    }

    unsafe extern "C" fn call(
        nb: *mut bindings::notifier_block,
        action: c_ulong,
        data: *mut c_void,
    ) -> c_int {
        let event = match action as u32 {
            bindings::module_state_MODULE_STATE_COMING => Event::Coming,
            bindings::module_state_MODULE_STATE_LIVE => Event::Live,
            bindings::module_state_MODULE_STATE_GOING => Event::Going,
            _ => return bindings::NOTIFY_DONE as c_int,
        };
        // SAFETY: `nb` is the `nb` field of a `Registration<T>`, because
        // only `new` installs this callback.
        let this =
            unsafe { &*kernel::container_of!(nb.cast::<Opaque<_>>(), Self, nb) };
        let Some(ptr) = NonNull::new(data.cast::<bindings::module>()) else {
            return bindings::NOTIFY_DONE as c_int;
        };
        // INVARIANT: The module chain passes a valid `struct module` that
        // lives at least until the callback returns.
        let module = Module {
            ptr,
            _p: PhantomData,
        };
        match this.handler.notify(event, &module) {
            Ok(()) => bindings::NOTIFY_OK as c_int,
            // SAFETY: A C function with no preconditions.
            Err(e) => unsafe { modwatch_notifier_from_errno(e.to_errno()) },
        }
    }
}

#[pinned_drop]
impl<T: Handler> PinnedDrop for Registration<T> {
    fn drop(self: Pin<&mut Self>) {
        // SAFETY: By the type invariant `nb` is registered. Unregistering
        // waits for running callbacks, so none uses `self` afterwards.
        unsafe { bindings::unregister_module_notifier(self.nb.get()) };
    }
}
