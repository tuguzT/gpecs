use core::{ops::Range, ptr::NonNull};

use crate::slice::{
    ConstPtr, ConstSubslicePtr, MutPtr, MutSubslicePtr, NonNullSlicePtrAtIndex, SlicePtrAtIndex,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NonNullSubslicePtr<T> {
    ptr: T,
    len: usize,
}

impl<T> NonNullSubslicePtr<T> {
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

impl<T> NonNullSubslicePtr<T>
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

impl<T> NonNullSubslicePtr<T>
where
    T: NonNullSlicePtrAtIndex,
{
    #[inline]
    pub fn new(slice: NonNull<[T::Item]>) -> Self {
        let len = slice.len();
        let ptr = unsafe { T::from_parts(slice, 0) };
        unsafe { Self::from_parts(ptr, len) }
    }

    #[inline]
    pub fn as_item_ptr(self) -> NonNull<T::Item> {
        let Self { ptr, .. } = self;
        ptr.as_ptr()
    }

    #[inline]
    pub fn as_items(self) -> NonNull<[T::Item]> {
        let Self { ptr, len } = self;
        NonNull::slice_from_raw_parts(ptr.as_ptr(), len)
    }

    #[inline]
    pub fn cast_const(self) -> ConstSubslicePtr<ConstPtr<T::Ptrs>> {
        let Self { ptr, len } = self;

        let ptr = ptr.cast_const();
        unsafe { ConstSubslicePtr::from_parts(ptr, len) }
    }

    #[inline]
    pub fn cast_mut(self) -> MutSubslicePtr<MutPtr<T::Ptrs>> {
        let Self { ptr, len } = self;

        let ptr = ptr.cast_mut();
        unsafe { MutSubslicePtr::from_parts(ptr, len) }
    }
}
