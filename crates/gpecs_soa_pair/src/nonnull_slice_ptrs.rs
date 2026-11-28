use core::{
    cmp,
    fmt::{self, Debug},
    hash::{self, Hash},
    mem,
    ptr::NonNull,
};

use gpecs_ptr::slice::{ConstPtr, MutPtr, NonNullSlicePtrAtIndex, NonNullSubslicePtr};
use gpecs_soa::{
    traits::{SliceNonNullPtrs, Soa, SoaContext, SoaRaw, SoaRawContext},
    wrapper,
};

use crate::{
    KeyValueMutPtrs, KeyValueMutSlicePtrs, KeyValueMutSlices, KeyValueNonNullPtrs, KeyValuePtrs,
    KeyValueSlicePtrs, KeyValueSlices,
};

pub struct KeyValueNonNullSlicePtrs<'ctx, K, V, P = NonNull<K>>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
{
    keys: NonNullSubslicePtr<P>,
    values: wrapper::SliceNonNullPtrs<'ctx, V>,
}

impl<'ctx, K, V, P> KeyValueNonNullSlicePtrs<'ctx, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
{
    #[inline]
    #[track_caller]
    pub fn new(
        context: &'ctx V::Context,
        keys: NonNull<[K]>,
        values: SliceNonNullPtrs<'ctx, V>,
    ) -> Self {
        let keys_len = keys.len();
        let values_len = context.nonnull_slice_ptrs_len(&values);
        assert_eq!(keys_len, values_len);

        unsafe { Self::from_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_parts(keys: NonNull<[K]>, values: SliceNonNullPtrs<'ctx, V>) -> Self {
        let keys = NonNullSubslicePtr::new(keys);
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub fn from_ptrs(
        context: &'ctx V::Context,
        ptrs: KeyValueNonNullPtrs<'ctx, K, V, P>,
        len: usize,
    ) -> Self {
        let (key, value) = ptrs.into_parts();
        let keys = unsafe { NonNullSubslicePtr::from_parts(key, len) };
        let values = context.nonnull_slice_ptrs_from_raw_parts(value, len);
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_slice_ptrs(
        context: &'ctx V::Context,
        ptrs: KeyValueSlicePtrs<'ctx, K, V, ConstPtr<P::Ptrs>>,
    ) -> Self {
        let (keys, value) = ptrs.into_raw_parts();
        let keys = unsafe { keys.cast_nonnull_unchecked() };
        let values = unsafe { context.nonnull_slice_ptrs_from_slice_ptrs(value) };
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_mut_slice_ptrs(
        context: &'ctx V::Context,
        ptrs: KeyValueMutSlicePtrs<'ctx, K, V, MutPtr<P::Ptrs>>,
    ) -> Self {
        let (keys, value) = ptrs.into_raw_parts();
        let keys = unsafe { keys.cast_nonnull_unchecked() };
        let values = unsafe { context.nonnull_slice_ptrs_from_mut_slice_ptrs(value) };
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_raw_parts(
        keys: NonNullSubslicePtr<P>,
        values: SliceNonNullPtrs<'ctx, V>,
    ) -> Self {
        let values = wrapper::SliceNonNullPtrs::new(values);
        Self { keys, values }
    }

    #[inline]
    pub fn into_parts(self) -> (NonNull<[K]>, SliceNonNullPtrs<'ctx, V>) {
        let Self { keys, values } = self;
        (keys.as_items(), values.into_inner())
    }

    #[inline]
    pub fn into_raw_parts(self) -> (NonNullSubslicePtr<P>, SliceNonNullPtrs<'ctx, V>) {
        let Self { keys, values } = self;
        (keys, values.into_inner())
    }

    #[inline]
    pub fn len(&self) -> usize {
        let Self { keys, .. } = self;
        keys.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn into_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValuePtrs<'ctx, K, V, ConstPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let key = keys.as_ptr().cast_const();
        let value = context.nonnull_slice_ptrs_as_ptrs(values.into_inner());
        KeyValuePtrs::new(key, value)
    }

    #[inline]
    pub fn into_mut_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueMutPtrs<'ctx, K, V, MutPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let key = keys.as_ptr().cast_mut();
        let value = context.nonnull_slice_ptrs_as_mut_ptrs(values.into_inner());
        KeyValueMutPtrs::new(key, value)
    }

    #[inline]
    pub fn into_nonnull_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueNonNullPtrs<'ctx, K, V, P> {
        let Self { keys, values } = self;

        let key = keys.as_ptr();
        let value = context.nonnull_slice_ptrs_as_nonnull_ptrs(values.into_inner());
        KeyValueNonNullPtrs::new(key, value)
    }

    #[inline]
    pub fn into_slice_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueSlicePtrs<'ctx, K, V, ConstPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let keys = keys.cast_const();
        let values = context.nonnull_slice_ptrs_as_slice_ptrs(values.into_inner());
        unsafe { KeyValueSlicePtrs::from_raw_parts(keys, values) }
    }

    #[inline]
    pub fn into_mut_slice_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueMutSlicePtrs<'ctx, K, V, MutPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let keys = keys.cast_mut();
        let values = context.nonnull_slice_ptrs_as_mut_slice_ptrs(values.into_inner());
        unsafe { KeyValueMutSlicePtrs::from_raw_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn drop_in_place(self, context: &V::Context) {
        let Self { keys, values } = self;

        if mem::needs_drop::<K>() {
            for i in 0..keys.len() {
                unsafe { keys.as_ptr().add(i).drop_in_place() }
            }
        }
        unsafe { context.nonnull_slices_drop_in_place(values.into_inner()) }
    }
}

impl<'ctx, 'a, K, V, P> KeyValueNonNullSlicePtrs<'ctx, K, V, P>
where
    V: Soa<'a> + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
{
    #[inline]
    pub unsafe fn as_ref(self, context: &'ctx V::Context) -> KeyValueSlices<'ctx, 'a, K, V, P> {
        let (keys, value) = self.into_raw_parts();

        let value = unsafe { context.slices_from_nonnull_slice_ptrs(value) };
        unsafe { KeyValueSlices::from_raw_parts(keys, value) }
    }

    #[inline]
    pub unsafe fn as_mut(self, context: &'ctx V::Context) -> KeyValueMutSlices<'ctx, 'a, K, V, P> {
        let (keys, value) = self.into_raw_parts();

        let value = unsafe { context.mut_slices_from_nonnull_slice_ptrs(value) };
        unsafe { KeyValueMutSlices::from_raw_parts(keys, value) }
    }
}

impl<K, V, P> Debug for KeyValueNonNullSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx> SliceNonNullPtrs<'ctx, V>: Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { keys, values } = self;

        let keys = keys.as_items();
        f.debug_struct("KeyValueNonNullSlicePtrs")
            .field("keys", &keys)
            .field("values", values)
            .finish()
    }
}

impl<K, V, P> PartialEq for KeyValueNonNullSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K> + PartialEq,
    for<'ctx> SliceNonNullPtrs<'ctx, V>: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values) == other
    }
}

impl<K, V, P> Eq for KeyValueNonNullSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K> + Eq,
    for<'ctx> SliceNonNullPtrs<'ctx, V>: Eq,
{
}

impl<K, V, P> PartialOrd for KeyValueNonNullSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K> + PartialOrd,
    for<'ctx> SliceNonNullPtrs<'ctx, V>: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values).partial_cmp(&other)
    }
}

impl<K, V, P> Ord for KeyValueNonNullSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K> + Ord,
    for<'ctx> SliceNonNullPtrs<'ctx, V>: Ord,
{
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values).cmp(&other)
    }
}

impl<K, V, P> Hash for KeyValueNonNullSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K> + Hash,
    for<'ctx> SliceNonNullPtrs<'ctx, V>: Hash,
{
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        let Self { keys, values } = self;
        (keys, values).hash(state);
    }
}

impl<K, V, P> Clone for KeyValueNonNullSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
{
    #[inline]
    fn clone(&self) -> Self {
        let Self { keys, ref values } = *self;

        let values = values.clone();
        Self { keys, values }
    }
}

impl<K, V, P> Copy for KeyValueNonNullSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx> SliceNonNullPtrs<'ctx, V>: Copy,
{
}
