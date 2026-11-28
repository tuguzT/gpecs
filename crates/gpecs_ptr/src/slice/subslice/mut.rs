use core::{ops::Range, ptr};

use crate::slice::{
    ConstPtr, ConstSubslicePtr, MutSlicePtrAtIndex, NonNullPtr, NonNullSubslicePtr, SlicePtrAtIndex,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MutSubslicePtr<T> {
    ptr: T,
    len: usize,
}

impl<T> MutSubslicePtr<T> {
    #[inline]
    pub unsafe fn from_parts(ptr: T, len: usize) -> Self {
        Self { ptr, len }
    }

    #[inline]
    pub fn into_parts(self) -> (T, usize) {
        let Self { ptr, len } = self;
        (ptr, len)
    }

    #[inline]
    pub fn len(&self) -> usize {
        let Self { len, .. } = *self;
        len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> MutSubslicePtr<T>
where
    T: SlicePtrAtIndex,
{
    #[inline]
    pub fn as_ptr(self) -> T {
        let Self { ptr, .. } = self;
        ptr
    }

    #[inline]
    pub fn start(self) -> usize {
        let Self { ptr, .. } = self;
        ptr.index()
    }

    #[inline]
    pub fn end(self) -> usize {
        let Self { ptr, len } = self;
        unsafe { ptr.index().unchecked_add(len) }
    }

    #[inline]
    pub fn as_range(self) -> Range<usize> {
        self.start()..self.end()
    }
}

impl<T> MutSubslicePtr<T>
where
    T: MutSlicePtrAtIndex,
{
    #[inline]
    #[expect(clippy::not_unsafe_ptr_arg_deref, reason = "false positive")]
    pub fn new(slice: *mut [T::Item]) -> Self {
        let len = slice.len();
        let ptr = unsafe { T::from_parts(slice, 0) };
        unsafe { Self::from_parts(ptr, len) }
    }

    #[inline]
    pub fn as_item_ptr(self) -> *const T::Item {
        let Self { ptr, .. } = self;
        ptr.as_ptr()
    }

    #[inline]
    pub fn as_mut_item_ptr(self) -> *mut T::Item {
        let Self { ptr, .. } = self;
        ptr.as_mut_ptr()
    }

    #[inline]
    pub fn as_items(self) -> *const [T::Item] {
        let Self { ptr, len } = self;
        ptr::slice_from_raw_parts(ptr.as_ptr(), len)
    }

    #[inline]
    pub fn as_mut_items(self) -> *mut [T::Item] {
        let Self { ptr, len } = self;
        ptr::slice_from_raw_parts_mut(ptr.as_mut_ptr(), len)
    }

    #[inline]
    pub fn cast_const(self) -> ConstSubslicePtr<ConstPtr<T::Ptrs>> {
        let Self { ptr, len } = self;

        let ptr = ptr.cast_const();
        unsafe { ConstSubslicePtr::from_parts(ptr, len) }
    }

    #[inline]
    pub fn cast_nonnull(self) -> Option<NonNullSubslicePtr<NonNullPtr<T::Ptrs>>> {
        let Self { ptr, len } = self;

        let ptr = ptr.cast_nonnull()?;
        let ptr = unsafe { NonNullSubslicePtr::from_parts(ptr, len) };
        Some(ptr)
    }

    #[inline]
    pub unsafe fn cast_nonnull_unchecked(self) -> NonNullSubslicePtr<NonNullPtr<T::Ptrs>> {
        let Self { ptr, len } = self;

        let ptr = unsafe { ptr.cast_nonnull_unchecked() };
        unsafe { NonNullSubslicePtr::from_parts(ptr, len) }
    }
}
