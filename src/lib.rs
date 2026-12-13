#![feature(
    no_core,
    lang_items,
    rustc_attrs,
    decl_macro,
    prelude_import,
    intrinsics,
    staged_api,
    optin_builtin_traits,
    negative_impls
)]
#![no_core]

#[prelude_import]
#[allow(unused)]
use prelude::rust_2021::*;

mod prelude {
    pub mod rust_2021 {
        pub use crate::option::Option::{self, None, Some};
        pub use crate::result::Result::{self, Err, Ok};

        pub use crate::macros::*;

        pub use crate::marker::{Copy, PhantomData, PhantomPinned, Send, Sized, Sync};

        pub use crate::clone::Clone;

        pub use crate::default::Default;

        pub use crate::ops::{Deref, DerefMut, Drop, FnMut, FnOnce};
    }
}

pub mod option {
    pub enum Option<T> {
        #[lang = "Some"]
        Some(T),
        #[lang = "None"]
        None,
    }
}

pub mod iter {
    pub trait Iterator {
        type Item;

        #[lang = "next"]
        fn next(&mut self) -> Option<Self::Item>;

        #[inline]
        fn size_hint(&self) -> (usize, Option<usize>) {
            (0, None)
        }
    }

    pub trait IntoIterator {
        type Item;

        type IntoIter: Iterator<Item = Self::Item>;

        #[lang = "into_iter"]
        fn into_iter(self) -> Self::IntoIter;
    }

    impl<I: Iterator> IntoIterator for I {
        type Item = I::Item;
        type IntoIter = I;

        fn into_iter(self) -> I {
            self
        }
    }
}

pub mod result {
    use crate::ops::Try;

    pub enum Result<T, E> {
        #[lang = "Ok"]
        Ok(T),
        #[lang = "Err"]
        Err(E),
    }

    impl<T, E> Try for Result<T, E> {
        type Ok = T;
        type Error = E;

        #[inline]
        fn into_result(self) -> Self {
            self
        }

        #[inline]
        fn from_ok(v: T) -> Self {
            Ok(v)
        }

        #[inline]
        fn from_error(v: E) -> Self {
            Err(v)
        }
    }
}

pub mod ffi {
    #[repr(u8)]
    pub enum c_void {
        __variant1,
        __variant2,
    }

    // NOTE: This is also not from Rust 1.49 but from a more recent version of core
    #[lang = "CStr"]
    #[repr(transparent)]
    pub struct CStr {
        _inner: [c_char],
    }

    // NOTE: These types are in `std` in Rust 1.49, but RfL expects a more recent version of
    // Rust which defines the FFI types within `core`. So we'll need to patch them in for the version
    // of `core` we use for compiling RfL
    pub type c_char = i8;
    pub type c_schar = i8;
    pub type c_uchar = u8;
    pub type c_short = i16;
    pub type c_ushort = u16;
    pub type c_int = i32;
    pub type c_uint = u32;
    pub type c_long = i64;
    pub type c_ulong = u64;
    pub type c_longlong = i64;
    pub type c_ulonglong = u64;
    pub type c_float = f32;
    pub type c_double = f64;
}

pub mod default {
    pub trait Default: Sized {
        fn default() -> Self;
    }
}

pub mod mem {
    use crate::clone::Clone;
    use crate::marker::{Copy, Sized};
    use crate::ops::{Deref, DerefMut};
    use crate::ptr;

    pub const fn size_of<T>() -> usize {
        crate::intrinsics::size_of::<T>()
    }

    #[lang = "manually_drop"]
    #[derive(Copy, Clone)]
    // , Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct ManuallyDrop<T: ?Sized> {
        value: T,
    }

    impl<T: ?Sized> Deref for ManuallyDrop<T> {
        type Target = T;
        #[inline(always)]
        fn deref(&self) -> &T {
            &self.value
        }
    }

    impl<T: ?Sized> DerefMut for ManuallyDrop<T> {
        #[inline(always)]
        fn deref_mut(&mut self) -> &mut T {
            &mut self.value
        }
    }

    // Lang item so we can wrap other types in it. This is useful for generators.
    #[lang = "maybe_uninit"]
    #[derive(Copy)]
    #[repr(transparent)]
    pub union MaybeUninit<T> {
        uninit: (),
        value: ManuallyDrop<T>,
    }

    impl<T> MaybeUninit<T> {
        pub const fn uninit() -> MaybeUninit<T> {
            MaybeUninit { uninit: () }
        }

        pub unsafe fn assume_init_drop(&mut self) {
            unsafe { ptr::drop_in_place(self.as_mut_ptr()) }
        }

        #[inline(always)]
        pub unsafe fn assume_init_mut(&mut self) -> &mut T {
            // SAFETY: the caller must guarantee that `self` is initialized.
            // This also means that `self` must be a `value` variant.
            unsafe {
                // intrinsics::assert_inhabited::<T>();
                &mut *self.value
            }
        }

        pub const fn as_mut_ptr(&mut self) -> *mut T {
            // `MaybeUninit` and `ManuallyDrop` are both `repr(transparent)` so we can cast the pointer.
            self as *mut _ as *mut T
        }
    }

    impl<T: Copy> Clone for MaybeUninit<T> {
        #[inline(always)]
        fn clone(&self) -> Self {
            // Not calling `T::clone()`, we cannot know if we are initialized enough for that.
            *self
        }
    }
}

pub mod ptr {
    use crate::intrinsics;
    use crate::marker::Sized;

    #[repr(transparent)]
    #[rustc_layout_scalar_valid_range_start(1)]
    #[rustc_nonnull_optimization_guaranteed]
    pub struct NonNull<T: ?Sized> {
        _pointer: *const T,
    }

    #[lang = "drop_in_place"]
    pub unsafe fn drop_in_place<T: ?Sized>(to_drop: *mut T) {
        // Code here does not matter - this is replaced by the
        // real drop glue by the compiler.
    }

    #[inline]
    pub unsafe fn write<T>(dst: *mut T, src: T) {
        // SAFETY: the caller must uphold the safety contract for `move_val_init`.
        unsafe { intrinsics::move_val_init(&mut *dst, src) }
    }

    #[lang = "mut_ptr"]
    impl<T: ?Sized> *mut T {
        pub unsafe fn write(self, val: T)
        where
            T: Sized,
        {
            unsafe { write(self, val) }
        }
    }
}

pub mod panicking {
    #[lang = "panic"] // needed by codegen for panic on overflow and other `Assert` MIR terminators
    pub const fn panic(_: &'static str) -> ! {
        // FIXME: We need Rust-GCC/gccrs#5118 to be fixed before this can be implemented
        // properly, otherwise asserting in const contexts triggers an error about calling non-const
        // functions from const contexts.
        // FIXME: Display a message for now?

        // super::intrinsics::abort()
    }

    pub const fn panic_str(_: &str) -> ! {
        // FIXME: Likewise ^

        // super::intrinsics::abort()
    }
}

pub mod intrinsics {
    extern "rust-intrinsic" {
        #[rustc_const_stable(feature = "const_size_of", since = "1.40.0")]
        pub fn size_of<T>() -> usize;

        #[rustc_const_stable(feature = "const_abort", since = "1.40.0")]
        pub fn abort() -> !;

        pub fn move_val_init<T>(dst: *mut T, src: T);
    }
}

pub mod num {
    use crate::marker::PhantomData;
    use crate::marker::{Clone, Copy};

    // FIXME: This is a stub and does not have *any* behavior for now. This is just for compiling RfL, not running it
    #[repr(transparent)]
    pub struct NonZero<T>(PhantomData<T>);

    // #[repr(transparent)]
    // #[rustc_nonnull_optimization_guaranteed]
    // #[rustc_diagnostic_item = "NonZero"]
    // pub struct NonZero<T: ZeroablePrimitive>(T::NonZeroInner);

    // #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Default, Hash)]
    #[derive(Clone, Copy, Default)]
    #[repr(transparent)]
    pub struct Wrapping<T>(pub T);
}

pub mod ops {
    use crate::marker::Sized;

    #[lang = "deref"]
    pub trait Deref {
        /// The resulting type after dereferencing.
        #[rustc_diagnostic_item = "deref_target"]
        type Target: ?Sized;

        /// Dereferences the value.
        #[must_use]
        #[rustc_diagnostic_item = "deref_method"]
        fn deref(&self) -> &Self::Target;
    }

    impl<T: ?Sized> Deref for &T {
        type Target = T;

        fn deref(&self) -> &T {
            *self
        }
    }

    impl<T: ?Sized> Deref for &mut T {
        type Target = T;

        fn deref(&self) -> &T {
            *self
        }
    }

    #[lang = "deref_mut"]
    pub trait DerefMut: Deref {
        /// Mutably dereferences the value.
        fn deref_mut(&mut self) -> &mut Self::Target;
    }

    impl<T: ?Sized> !DerefMut for &T {}

    impl<T: ?Sized> DerefMut for &mut T {
        fn deref_mut(&mut self) -> &mut T {
            *self
        }
    }

    #[lang = "fn_once"]
    #[rustc_paren_sugar]
    #[fundamental] // so that regex can rely that `&str: !FnMut`
    #[must_use = "closures are lazy and do nothing unless called"]
    pub trait FnOnce<Args> {
        /// The returned type after the call operator is used.
        #[lang = "fn_once_output"]
        type Output;

        /// Performs the call operation.
        #[unstable(feature = "fn_traits", issue = "29625")]
        extern "rust-call" fn call_once(self, args: Args) -> Self::Output;
    }

    #[lang = "fn_mut"]
    #[rustc_paren_sugar]
    #[fundamental] // so that regex can rely that `&str: !FnMut`
    #[must_use = "closures are lazy and do nothing unless called"]
    pub trait FnMut<Args>: FnOnce<Args> {
        /// Performs the call operation.
        #[unstable(feature = "fn_traits", issue = "29625")]
        extern "rust-call" fn call_mut(&mut self, args: Args) -> Self::Output;
    }

    #[lang = "drop"]
    pub trait Drop {
        fn drop(&mut self);
    }

    #[lang = "try"]
    pub trait Try {
        type Ok;
        type Error;

        #[lang = "into_result"]
        fn into_result(self) -> Result<Self::Ok, Self::Error>;

        #[lang = "from_error"]
        fn from_error(v: Self::Error) -> Self;

        #[lang = "from_ok"]
        fn from_ok(v: Self::Ok) -> Self;
    }
}

pub mod marker {
    use crate::clone::Clone;

    #[lang = "sized"]
    #[rustc_on_unimplemented(
        message = "the size for values of type `{Self}` cannot be known at compilation time",
        label = "doesn't have a size known at compile-time"
    )]
    #[fundamental] // for Default, for example, which requires that `[T]: !Default` be evaluatable
    #[rustc_specialization_trait]
    pub trait Sized {
        // Empty.
    }

    #[lang = "copy"]
    // FIXME(matthewjasper) This allows copying a type that doesn't implement
    // `Copy` because of unsatisfied lifetime bounds (copying `A<'_>` when only
    // `A<'static>: Copy` and `A<'_>: Clone`).
    // We have this attribute here for now only because there are quite a few
    // existing specializations on `Copy` that already exist in the standard
    // library, and there's no way to safely have this behavior right now.
    #[rustc_unsafe_specialization_marker]
    pub trait Copy: Clone {
        // Empty.
    }

    #[lang = "phantom_data"]
    pub struct PhantomData<T: ?Sized>;

    #[derive(Copy, Clone)]
    // Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
    pub struct PhantomPinned;

    #[lang = "sync"]
    pub unsafe auto trait Sync {}

    impl<T: ?Sized> !Sync for *const T {}
    impl<T: ?Sized> !Sync for *mut T {}

    pub unsafe auto trait Send {}

    impl<T: ?Sized> !Send for *const T {}
    impl<T: ?Sized> !Send for *mut T {}
}

pub mod clone {
    use crate::marker::Sized;

    #[lang = "clone"]
    pub trait Clone: Sized {
        /// Returns a copy of the value.
        ///
        /// # Examples
        ///
        /// ```
        /// let hello = "Hello"; // &str implements Clone
        ///
        /// assert_eq!("Hello", hello.clone());
        /// ```
        #[must_use = "cloning is often expensive and is not expected to have side effects"]
        fn clone(&self) -> Self;

        /// Performs copy-assignment from `source`.
        ///
        /// `a.clone_from(&b)` is equivalent to `a = b.clone()` in functionality,
        /// but can be overridden to reuse the resources of `a` to avoid unnecessary
        /// allocations.
        #[inline]
        fn clone_from(&mut self, source: &Self) {
            *self = source.clone()
        }
    }

    /// Derive macro generating an impl of the trait `Clone`.
    #[rustc_builtin_macro]
    #[allow_internal_unstable(core_intrinsics, derive_clone_copy)]
    pub macro Clone($item:item) {
        /* compiler built-in */
    }
}

pub mod convert {
    use crate::clone::Clone;

    #[derive(Copy)]
    pub enum Infallible {}

    impl Clone for Infallible {
        fn clone(&self) -> Infallible {
            match *self {}
        }
    }

    pub trait From<T>: Sized {
        /// Performs the conversion.
        #[lang = "from"]
        fn from(_: T) -> Self;
    }

    impl<T> From<T> for T {
        fn from(t: T) -> T {
            t
        }
    }
}

pub mod cell {
    use crate::marker::Sized;

    #[lang = "unsafe_cell"]
    #[repr(transparent)]
    #[repr(no_niche)] // rust-lang/rust#68303.
    pub struct UnsafeCell<T: ?Sized> {
        _value: T,
    }
}

pub mod pin {
    use crate::ops::Deref;

    #[lang = "pin"]
    #[fundamental]
    #[repr(transparent)]
    #[derive(Copy, Clone)]
    pub struct Pin<P> {
        pointer: P,
    }

    impl<P: Deref> Pin<P> {
        #[lang = "new_unchecked"]
        #[inline(always)]
        pub const unsafe fn new_unchecked(pointer: P) -> Pin<P> {
            Pin { pointer }
        }

        pub const unsafe fn into_inner_unchecked(pin: Pin<P>) -> P {
            pin.pointer
        }
    }
}

#[macro_use]
pub mod macros {
    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! assert {
        ($cond:expr $(,)?) => {{ /* compiler built-in */ }};
        ($cond:expr, $($arg:tt)+) => {{ /* compiler built-in */ }};
    }

    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! concat {
        ($($e:expr),* $(,)?) => {{ /* compiler built-in */ }};
    }

    #[rustc_builtin_macro]
    #[macro_export]
    macro_rules! stringify {
        ($($t:tt)*) => {
            /* compiler built-in */
        };
    }

    #[macro_export]
    macro_rules! panic {
        () => {
            $crate::panic!("explicit panic")
        };
        ($msg:literal $(,)?) => {
            $crate::panicking::panic($msg)
        };
        ($msg:expr $(,)?) => {
            $crate::panicking::panic_str($msg)
        };
        ($fmt:expr, $($arg:tt)+) => {
            // NOTE: This is wrong, but we don't care since we just want to abort
            $crate::panicking::panic_str($fmt)
        };
    }
}
