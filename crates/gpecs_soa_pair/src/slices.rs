use core::{
    cmp,
    fmt::{self, Debug},
    hash::{self, Hash},
    marker::PhantomData,
    ptr::NonNull,
};

use gpecs_ptr::slice::{
    ConstPtr, ConstSlicePtrAtIndex, NonNullSlicePtrAtIndex, NonNullSubslicePtr,
};
use gpecs_soa::{
    traits::{Slices, Soa, SoaContext, SoaOwned},
    wrapper,
};

use crate::{KeyValueNonNullPtrs, KeyValueNonNullSlicePtrs, KeyValuePtrs, KeyValueSlicePtrs};

pub struct KeyValueSlices<'ctx, 'a, K, V, P = *const K>
where
    V: Soa<'a> + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
{
    keys: NonNullSubslicePtr<P>,
    values: wrapper::Slices<'ctx, 'a, V>,
    marker: PhantomData<&'a [K]>,
}

impl<'ctx, 'a, K, V, P> KeyValueSlices<'ctx, 'a, K, V, P>
where
    V: Soa<'a> + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
{
    #[inline]
    #[track_caller]
    pub fn new(context: &'ctx V::Context, keys: &'a [K], values: Slices<'ctx, 'a, V>) -> Self {
        let keys_len = keys.len();
        let values_len = context.slices_len(&values);
        assert_eq!(keys_len, values_len);

        unsafe { Self::from_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_parts(keys: &'a [K], values: Slices<'ctx, 'a, V>) -> Self {
        let keys = NonNull::from_ref(keys);
        let keys = NonNullSubslicePtr::new(keys);
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_raw_parts(keys: NonNullSubslicePtr<P>, values: Slices<'ctx, 'a, V>) -> Self {
        Self {
            keys,
            values: wrapper::Slices::new(values),
            marker: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_ptrs(
        context: &'ctx V::Context,
        data: KeyValuePtrs<'ctx, K, V, ConstPtr<P::Ptrs>>,
        len: usize,
    ) -> Self {
        let (key, values) = data.into_parts();
        let keys = unsafe { NonNullSubslicePtr::from_parts(key.cast_nonnull_unchecked(), len) };
        let values = unsafe { context.slices_from_raw_parts(values, len) };
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_nonnull_ptrs(
        context: &'ctx V::Context,
        data: KeyValueNonNullPtrs<'ctx, K, V, P>,
        len: usize,
    ) -> Self {
        let (key, values) = data.into_parts();
        let keys = unsafe { NonNullSubslicePtr::from_parts(key, len) };
        let values = unsafe { context.slices_from_parts(values, len) };
        unsafe { Self::from_raw_parts(keys, values) }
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
    pub fn into_raw_parts(self) -> (NonNullSubslicePtr<P>, Slices<'ctx, 'a, V>) {
        let Self { keys, values, .. } = self;
        (keys, values.into_inner())
    }

    #[inline]
    pub fn into_parts(self) -> (&'a [K], Slices<'ctx, 'a, V>) {
        let Self { keys, values, .. } = self;

        let keys = unsafe { keys.as_items().as_ref() };
        (keys, values.into_inner())
    }

    #[inline]
    pub fn into_slice_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueSlicePtrs<'ctx, K, V, ConstPtr<P::Ptrs>> {
        let Self { keys, values, .. } = self;

        let keys = keys.cast_const();
        let values = context.slices_as_slice_ptrs(values.into_inner());
        unsafe { KeyValueSlicePtrs::from_raw_parts(keys, values) }
    }

    #[inline]
    pub fn into_nonnull_slice_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueNonNullSlicePtrs<'ctx, K, V, P> {
        let Self { keys, values, .. } = self;

        let values = context.slices_as_nonnull_slice_ptrs(values.into_inner());
        unsafe { KeyValueNonNullSlicePtrs::from_raw_parts(keys, values) }
    }

    #[inline]
    pub fn into_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValuePtrs<'ctx, K, V, ConstPtr<P::Ptrs>> {
        let Self { keys, values, .. } = self;

        let key = keys.as_ptr().cast_const();
        let values = context.slices_as_ptrs(values.into_inner());
        KeyValuePtrs::new(key, values)
    }

    #[inline]
    pub fn into_nonnull_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueNonNullPtrs<'ctx, K, V, P> {
        let Self { keys, values, .. } = self;

        let key = keys.as_ptr();
        let values = context.slices_as_nonnull_ptrs(values.into_inner());
        KeyValueNonNullPtrs::new(key, values)
    }
}

impl<K, V, P> Debug for KeyValueSlices<'_, '_, K, V, P>
where
    K: Debug,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { keys, values, .. } = self;

        let keys = unsafe { keys.as_items().as_ref() };
        f.debug_struct("KeyValueSlices")
            .field("keys", &keys)
            .field("values", values)
            .finish()
    }
}

impl<K, V, P> Default for KeyValueSlices<'_, '_, K, V, P>
where
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: Default,
{
    #[inline]
    fn default() -> Self {
        let keys = Default::default();
        let values = Slices::<V>::default();
        unsafe { Self::from_parts(keys, values) }
    }
}

impl<K, V, P> PartialEq for KeyValueSlices<'_, '_, K, V, P>
where
    K: PartialEq,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        let Self { keys, values, .. } = self;

        let keys = unsafe { keys.as_items().as_ref() };
        let other_keys = unsafe { other.keys.as_items().as_ref() };

        let other = (other_keys, &other.values);
        (keys, values) == other
    }
}

impl<K, V, P> Eq for KeyValueSlices<'_, '_, K, V, P>
where
    K: Eq,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: Eq,
{
}

impl<K, V, P> PartialOrd for KeyValueSlices<'_, '_, K, V, P>
where
    K: PartialOrd,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        let Self { keys, values, .. } = self;

        let keys = unsafe { keys.as_items().as_ref() };
        let other_keys = unsafe { other.keys.as_items().as_ref() };

        let other = (other_keys, &other.values);
        (keys, values).partial_cmp(&other)
    }
}

impl<K, V, P> Ord for KeyValueSlices<'_, '_, K, V, P>
where
    K: Ord,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: Ord,
{
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        let Self { keys, values, .. } = self;

        let keys = unsafe { keys.as_items().as_ref() };
        let other_keys = unsafe { other.keys.as_items().as_ref() };

        let other = (other_keys, &other.values);
        (keys, values).cmp(&other)
    }
}

impl<K, V, P> Hash for KeyValueSlices<'_, '_, K, V, P>
where
    K: Hash,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: Hash,
{
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        let Self { keys, values, .. } = self;

        let keys = unsafe { keys.as_items().as_ref() };
        (keys, values).hash(state);
    }
}

impl<K, V, P> Clone for KeyValueSlices<'_, '_, K, V, P>
where
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: Clone,
{
    #[inline]
    fn clone(&self) -> Self {
        let Self {
            keys,
            marker,
            ref values,
        } = *self;

        let values = values.clone();
        Self {
            keys,
            values,
            marker,
        }
    }
}

impl<K, V, P> Copy for KeyValueSlices<'_, '_, K, V, P>
where
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> Slices<'ctx, 'a, V>: Copy,
{
}
