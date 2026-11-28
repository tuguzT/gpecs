use core::{ops::Range, ptr};

use crate::slice::{
    ConstSlicePtrAtIndex, MutPtr, MutSubslicePtr, NonNullPtr, NonNullSubslicePtr, SlicePtrAtIndex,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstSubslicePtr<T> {
    ptr: T,
    len: usize,
}

impl<T> ConstSubslicePtr<T> {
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

impl<T> ConstSubslicePtr<T>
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

impl<T> ConstSubslicePtr<T>
where
    T: ConstSlicePtrAtIndex,
{
    #[inline]
    #[expect(clippy::not_unsafe_ptr_arg_deref, reason = "false positive")]
    pub fn new(slice: *const [T::Item]) -> Self {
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
    pub fn as_items(self) -> *const [T::Item] {
        let Self { ptr, len } = self;
        ptr::slice_from_raw_parts(ptr.as_ptr(), len)
    }

    #[inline]
    pub fn cast_mut(self) -> MutSubslicePtr<MutPtr<T::Ptrs>> {
        let Self { ptr, len } = self;

        let ptr = ptr.cast_mut();
        unsafe { MutSubslicePtr::from_parts(ptr, len) }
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
