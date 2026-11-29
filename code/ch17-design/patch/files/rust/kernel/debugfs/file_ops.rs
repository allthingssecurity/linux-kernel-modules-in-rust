// SPDX-License-Identifier: GPL-2.0
// Copyright (C) 2025 Google LLC.

use super::{
    BinaryReader,
    BinaryWriter,
    Reader,
    Writer, //
};

use crate::{
    debugfs::callback_adapters::Adapter,
    fmt,
    fs::file,
    prelude::*,
    seq_file::SeqFile,
    seq_print,
    uaccess::UserSlice, //
};

use core::marker::PhantomData;

/// # Invariant
///
/// `FileOps<T>` will always contain an `operations` which is safe to use for a file backed
/// off an inode which has a pointer to a `T` in its private data that is safe to convert
/// into a reference, and whose `aux` data points to `callbacks`.
///
/// `operations` is always one of the `static` tables in this file, so it lives in the kernel
/// image and never in the memory of the module that created the file.
pub(super) struct FileOps<T> {
    #[cfg(CONFIG_DEBUG_FS)]
    operations: &'static bindings::file_operations,
    #[cfg(CONFIG_DEBUG_FS)]
    callbacks: &'static Callbacks,
    #[cfg(CONFIG_DEBUG_FS)]
    mode: u16,
    _phantom: PhantomData<T>,
}

impl<T> FileOps<T> {
    /// # Safety
    ///
    /// The caller asserts that the provided `operations` and `callbacks` are safe to use for a
    /// file whose inode has a pointer to `T` in its private data that is safe to convert into a
    /// reference, and whose `aux` data points to `callbacks`.
    const unsafe fn new(
        operations: &'static StaticFops,
        callbacks: &'static Callbacks,
        mode: u16,
    ) -> Self {
        Self {
            #[cfg(CONFIG_DEBUG_FS)]
            operations: &operations.0,
            #[cfg(CONFIG_DEBUG_FS)]
            callbacks,
            #[cfg(CONFIG_DEBUG_FS)]
            mode,
            _phantom: PhantomData,
        }
    }

    #[cfg(CONFIG_DEBUG_FS)]
    pub(crate) const fn mode(&self) -> u16 {
        self.mode
    }
}

impl<T: Adapter> FileOps<T> {
    pub(super) const fn adapt(&self) -> &FileOps<T::Inner> {
        // SAFETY: `Adapter` asserts that `T` can be legally cast to `T::Inner`.
        unsafe { core::mem::transmute(self) }
    }
}

#[cfg(CONFIG_DEBUG_FS)]
impl<T> FileOps<T> {
    /// Returns a `'static` reference to the inner `file_operations`.
    #[inline]
    pub(crate) fn fops(&self) -> &'static bindings::file_operations {
        self.operations
    }

    /// Returns the pointer to pass as the file's `aux` data.
    #[inline]
    pub(crate) fn aux(&self) -> *const c_void {
        core::ptr::from_ref(self.callbacks).cast()
    }
}

/// The parts of a DebugFS file that depend on `T`.
///
/// A [`FileOps`] stores these next to its `file_operations` and they are passed to DebugFS as
/// the file's `aux` data. The `static` tables below call them through the shims in this file.
///
/// DebugFS calls `release` and reads `owner` from a file's `file_operations` even after the
/// file has been removed, and the tables built here have no `owner`, so nothing would stop the
/// module that created the file from being unloaded while it is open. Keeping the tables in the
/// kernel image makes that safe: once a file is removed, DebugFS no longer calls `open`, `read`,
/// `write` or `llseek`, which are the only paths that reach these callbacks.
pub(super) struct Callbacks {
    show: Option<unsafe extern "C" fn(*mut bindings::seq_file, *mut c_void) -> c_int>,
    read: Option<
        unsafe extern "C" fn(
            *mut bindings::file,
            *mut c_char,
            usize,
            *mut bindings::loff_t,
        ) -> isize,
    >,
    write: Option<
        unsafe extern "C" fn(
            *mut bindings::file,
            *const c_char,
            usize,
            *mut bindings::loff_t,
        ) -> isize,
    >,
}

/// A `file_operations` table that can be stored in a `static`.
#[repr(transparent)]
pub(super) struct StaticFops(bindings::file_operations);

// SAFETY: The tables are never written to after initialization, and the kernel reads them from
// any thread.
unsafe impl Sync for StaticFops {}

/// Returns the [`Callbacks`] stored as the `aux` data of `file`.
///
/// # Safety
///
/// `file` must be a DebugFS file created with the `aux` data of a [`FileOps`], and DebugFS must
/// hold an active reference to it, as it does while calling `open`, `read`, `write` or `llseek`.
unsafe fn callbacks<'a>(file: *mut bindings::file) -> &'a Callbacks {
    // SAFETY: By the safety requirements, the `aux` data is the `&'static Callbacks` of a
    // `FileOps`. It lives in the module that created the file, and the active reference means
    // the file has not been removed yet, which that module does before it is unloaded.
    unsafe { &*bindings::debugfs_get_aux(file).cast::<Callbacks>() }
}

/// `open` of the `seq_file` based tables.
///
/// # Safety
///
/// Must only be used as `open` of a table in a [`FileOps`].
unsafe extern "C" fn seq_open(inode: *mut bindings::inode, file: *mut bindings::file) -> c_int {
    // SAFETY: DebugFS calls `open` with an active reference held.
    let show = unsafe { callbacks(file) }.show;
    // SAFETY:
    // * `file` is a live, not-yet-initialized file object, since we are its `open`.
    // * `show` is the `writer_act::<T>` of the `T` that the inode's private data points to, and
    //   `single_open` passes that pointer to it as the `seq_file`'s private data.
    unsafe { bindings::single_open(file, show, (*inode).i_private) }
}

/// `read` of the tables that call a [`Callbacks::read`].
///
/// # Safety
///
/// Must only be used as `read` of a table in a [`FileOps`].
unsafe extern "C" fn aux_read(
    file: *mut bindings::file,
    buf: *mut c_char,
    count: usize,
    ppos: *mut bindings::loff_t,
) -> isize {
    // SAFETY: DebugFS calls `read` with an active reference held.
    match unsafe { callbacks(file) }.read {
        // SAFETY: `read` was built for the data of this file, and the arguments come from the VFS.
        Some(read) => unsafe { read(file, buf, count, ppos) },
        None => EINVAL.to_errno() as isize,
    }
}

/// `write` of the tables that call a [`Callbacks::write`].
///
/// # Safety
///
/// Must only be used as `write` of a table in a [`FileOps`].
unsafe extern "C" fn aux_write(
    file: *mut bindings::file,
    buf: *const c_char,
    count: usize,
    ppos: *mut bindings::loff_t,
) -> isize {
    // SAFETY: DebugFS calls `write` with an active reference held.
    match unsafe { callbacks(file) }.write {
        // SAFETY: `write` was built for the data of this file, and the arguments come from the
        // VFS.
        Some(write) => unsafe { write(file, buf, count, ppos) },
        None => EINVAL.to_errno() as isize,
    }
}

static SEQ_READ_FOPS: StaticFops = StaticFops(bindings::file_operations {
    read: Some(bindings::seq_read),
    llseek: Some(bindings::seq_lseek),
    release: Some(bindings::single_release),
    open: Some(seq_open),
    ..pin_init::zeroed()
});

static SEQ_READ_WRITE_FOPS: StaticFops = StaticFops(bindings::file_operations {
    open: Some(seq_open),
    read: Some(bindings::seq_read),
    write: Some(aux_write),
    llseek: Some(bindings::seq_lseek),
    release: Some(bindings::single_release),
    ..pin_init::zeroed()
});

static WRITE_FOPS: StaticFops = StaticFops(bindings::file_operations {
    open: Some(write_only_open),
    write: Some(aux_write),
    llseek: Some(bindings::noop_llseek),
    ..pin_init::zeroed()
});

static BLOB_READ_FOPS: StaticFops = StaticFops(bindings::file_operations {
    read: Some(aux_read),
    llseek: Some(bindings::default_llseek),
    open: Some(bindings::simple_open),
    ..pin_init::zeroed()
});

static BLOB_WRITE_FOPS: StaticFops = StaticFops(bindings::file_operations {
    write: Some(aux_write),
    llseek: Some(bindings::default_llseek),
    open: Some(bindings::simple_open),
    ..pin_init::zeroed()
});

static BLOB_READ_WRITE_FOPS: StaticFops = StaticFops(bindings::file_operations {
    read: Some(aux_read),
    write: Some(aux_write),
    llseek: Some(bindings::default_llseek),
    open: Some(bindings::simple_open),
    ..pin_init::zeroed()
});

struct WriterAdapter<T>(T);

impl<'a, T: Writer> fmt::Display for WriterAdapter<&'a T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write(f)
    }
}

/// Prints private data stashed in a seq_file to that seq file.
///
/// # Safety
///
/// `seq` must point to a live `seq_file` whose private data is a valid pointer to a `T` which may
/// not have any unique references alias it during the call.
unsafe extern "C" fn writer_act<T: Writer + Sync>(
    seq: *mut bindings::seq_file,
    _: *mut c_void,
) -> c_int {
    // SAFETY: By caller precondition, this pointer is valid pointer to a `T`, and
    // there are not and will not be any unique references until we are done.
    let data = unsafe { &*((*seq).private.cast::<T>()) };
    // SAFETY: By caller precondition, `seq_file` points to a live `seq_file`, so we can lift
    // it.
    let seq_file = unsafe { SeqFile::from_raw(seq) };
    seq_print!(seq_file, "{}", WriterAdapter(data));
    0
}

// Work around lack of generic const items.
pub(crate) trait ReadFile<T> {
    const FILE_OPS: FileOps<T>;
}

impl<T: Writer + Sync> ReadFile<T> for T {
    const FILE_OPS: FileOps<T> = {
        let callbacks = &Callbacks {
            show: Some(writer_act::<Self>),
            read: None,
            write: None,
        };
        // SAFETY: `SEQ_READ_FOPS` is all stock `seq_file` implementations except for `seq_open`,
        // which calls `single_open` with `writer_act::<T>` from `callbacks`. `writer_act`'s only
        // requirement is that the inode's data pointer must point to a `T` that will outlive it,
        // which matches the `FileOps` requirements.
        unsafe { FileOps::new(&SEQ_READ_FOPS, callbacks, 0o400) }
    };
}

fn read<T: Reader + Sync>(data: &T, buf: *const c_char, count: usize) -> isize {
    let mut reader = UserSlice::new(UserPtr::from_ptr(buf as *mut c_void), count).reader();

    if let Err(e) = data.read_from_slice(&mut reader) {
        return e.to_errno() as isize;
    }

    count as isize
}

/// # Safety
///
/// `file` must be a valid pointer to a `file` struct.
/// The `private_data` of the file must contain a valid pointer to a `seq_file` whose
/// `private` data in turn points to a `T` that implements `Reader`.
/// `buf` must be a valid user-space buffer.
pub(crate) unsafe extern "C" fn write<T: Reader + Sync>(
    file: *mut bindings::file,
    buf: *const c_char,
    count: usize,
    _ppos: *mut bindings::loff_t,
) -> isize {
    // SAFETY: The file was opened with `single_open`, which sets `private_data` to a `seq_file`.
    let seq = unsafe { &mut *((*file).private_data.cast::<bindings::seq_file>()) };
    // SAFETY: By caller precondition, this pointer is live and points to a value of type `T`.
    let data = unsafe { &*(seq.private as *const T) };
    read(data, buf, count)
}

// A trait to get the file operations for a type.
pub(crate) trait ReadWriteFile<T> {
    const FILE_OPS: FileOps<T>;
}

impl<T: Writer + Reader + Sync> ReadWriteFile<T> for T {
    const FILE_OPS: FileOps<T> = {
        let callbacks = &Callbacks {
            show: Some(writer_act::<T>),
            read: None,
            write: Some(write::<T>),
        };
        // SAFETY: `SEQ_READ_WRITE_FOPS` is all stock `seq_file` implementations except for
        // `seq_open` and `aux_write`, which call `writer_act::<T>` and `write::<T>` from
        // `callbacks`.
        // `writer_act`'s only requirement is that the inode's data pointer must point to a `T`
        // that will outlive it, which matches the `FileOps` requirements.
        // `write` only requires that the file's private data pointer points to `seq_file`
        // which points to a `T` that will outlive it, which matches what `seq_open` provides.
        unsafe { FileOps::new(&SEQ_READ_WRITE_FOPS, callbacks, 0o600) }
    };
}

/// # Safety
///
/// `inode` must be a valid pointer to an `inode` struct.
/// `file` must be a valid pointer to a `file` struct.
unsafe extern "C" fn write_only_open(
    inode: *mut bindings::inode,
    file: *mut bindings::file,
) -> c_int {
    // SAFETY: The caller ensures that `inode` and `file` are valid pointers.
    unsafe { (*file).private_data = (*inode).i_private };
    0
}

/// # Safety
///
/// * `file` must be a valid pointer to a `file` struct.
/// * The `private_data` of the file must contain a valid pointer to a `T` that implements
///   `Reader`.
/// * `buf` must be a valid user-space buffer.
pub(crate) unsafe extern "C" fn write_only_write<T: Reader + Sync>(
    file: *mut bindings::file,
    buf: *const c_char,
    count: usize,
    _ppos: *mut bindings::loff_t,
) -> isize {
    // SAFETY: The caller ensures that `file` is a valid pointer and that `private_data` holds a
    // valid pointer to `T`.
    let data = unsafe { &*((*file).private_data as *const T) };
    read(data, buf, count)
}

pub(crate) trait WriteFile<T> {
    const FILE_OPS: FileOps<T>;
}

impl<T: Reader + Sync> WriteFile<T> for T {
    const FILE_OPS: FileOps<T> = {
        let callbacks = &Callbacks {
            show: None,
            read: None,
            write: Some(write_only_write::<T>),
        };
        // SAFETY:
        // * `write_only_open` populates the file private data with the inode private data
        // * `write_only_write`'s only requirement is that the private data of the file point to
        //   a `T` and be legal to convert to a shared reference, which `write_only_open`
        //   satisfies.
        unsafe { FileOps::new(&WRITE_FOPS, callbacks, 0o200) }
    };
}

extern "C" fn blob_read<T: BinaryWriter>(
    file: *mut bindings::file,
    buf: *mut c_char,
    count: usize,
    ppos: *mut bindings::loff_t,
) -> isize {
    // SAFETY:
    // - `file` is a valid pointer to a `struct file`.
    // - The type invariant of `FileOps` guarantees that `private_data` points to a valid `T`.
    let this = unsafe { &*((*file).private_data.cast::<T>()) };

    // SAFETY:
    // - `ppos` is a valid `file::Offset` pointer.
    // - We have exclusive access to `ppos`.
    let pos: &mut file::Offset = unsafe { &mut *ppos };

    let mut writer = UserSlice::new(UserPtr::from_ptr(buf.cast()), count).writer();

    let ret = || -> Result<isize> {
        let written = this.write_to_slice(&mut writer, pos)?;

        Ok(written.try_into()?)
    }();

    match ret {
        Ok(n) => n,
        Err(e) => e.to_errno() as isize,
    }
}

/// Representation of [`FileOps`] for read only binary files.
pub(crate) trait BinaryReadFile<T> {
    const FILE_OPS: FileOps<T>;
}

impl<T: BinaryWriter + Sync> BinaryReadFile<T> for T {
    const FILE_OPS: FileOps<T> = {
        let callbacks = &Callbacks {
            show: None,
            read: Some(blob_read::<T>),
            write: None,
        };

        // SAFETY:
        // - The private data of `struct inode` does always contain a pointer to a valid `T`.
        // - `simple_open()` stores the `struct inode`'s private data in the private data of the
        //   corresponding `struct file`.
        // - `blob_read()` re-creates a reference to `T` from the `struct file`'s private data.
        // - `default_llseek()` does not access the `struct file`'s private data.
        unsafe { FileOps::new(&BLOB_READ_FOPS, callbacks, 0o400) }
    };
}

extern "C" fn blob_write<T: BinaryReader>(
    file: *mut bindings::file,
    buf: *const c_char,
    count: usize,
    ppos: *mut bindings::loff_t,
) -> isize {
    // SAFETY:
    // - `file` is a valid pointer to a `struct file`.
    // - The type invariant of `FileOps` guarantees that `private_data` points to a valid `T`.
    let this = unsafe { &*((*file).private_data.cast::<T>()) };

    // SAFETY:
    // - `ppos` is a valid `file::Offset` pointer.
    // - We have exclusive access to `ppos`.
    let pos: &mut file::Offset = unsafe { &mut *ppos };

    let mut reader = UserSlice::new(UserPtr::from_ptr(buf.cast_mut().cast()), count).reader();

    let ret = || -> Result<isize> {
        let read = this.read_from_slice(&mut reader, pos)?;

        Ok(read.try_into()?)
    }();

    match ret {
        Ok(n) => n,
        Err(e) => e.to_errno() as isize,
    }
}

/// Representation of [`FileOps`] for write only binary files.
pub(crate) trait BinaryWriteFile<T> {
    const FILE_OPS: FileOps<T>;
}

impl<T: BinaryReader + Sync> BinaryWriteFile<T> for T {
    const FILE_OPS: FileOps<T> = {
        let callbacks = &Callbacks {
            show: None,
            read: None,
            write: Some(blob_write::<T>),
        };

        // SAFETY:
        // - The private data of `struct inode` does always contain a pointer to a valid `T`.
        // - `simple_open()` stores the `struct inode`'s private data in the private data of the
        //   corresponding `struct file`.
        // - `blob_write()` re-creates a reference to `T` from the `struct file`'s private data.
        // - `default_llseek()` does not access the `struct file`'s private data.
        unsafe { FileOps::new(&BLOB_WRITE_FOPS, callbacks, 0o200) }
    };
}

/// Representation of [`FileOps`] for read/write binary files.
pub(crate) trait BinaryReadWriteFile<T> {
    const FILE_OPS: FileOps<T>;
}

impl<T: BinaryWriter + BinaryReader + Sync> BinaryReadWriteFile<T> for T {
    const FILE_OPS: FileOps<T> = {
        let callbacks = &Callbacks {
            show: None,
            read: Some(blob_read::<T>),
            write: Some(blob_write::<T>),
        };

        // SAFETY:
        // - The private data of `struct inode` does always contain a pointer to a valid `T`.
        // - `simple_open()` stores the `struct inode`'s private data in the private data of the
        //   corresponding `struct file`.
        // - `blob_read()` re-creates a reference to `T` from the `struct file`'s private data.
        // - `blob_write()` re-creates a reference to `T` from the `struct file`'s private data.
        // - `default_llseek()` does not access the `struct file`'s private data.
        unsafe { FileOps::new(&BLOB_READ_WRITE_FOPS, callbacks, 0o600) }
    };
}
