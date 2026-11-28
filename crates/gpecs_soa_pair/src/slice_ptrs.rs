use core::{
    cmp,
    fmt::{self, Debug},
    hash::{self, Hash},
};

use gpecs_ptr::slice::{ConstSlicePtrAtIndex, ConstSubslicePtr, MutPtr, NonNullPtr};
use gpecs_soa::{
    traits::{SlicePtrs, Soa, SoaContext, SoaRaw, SoaRawContext},
    wrapper,
};

use crate::{KeyValueMutSlicePtrs, KeyValuePtrs, KeyValueSlices};

pub struct KeyValueSlicePtrs<'ctx, K, V, P = *const K>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K>,
{
    keys: ConstSubslicePtr<P>,
    values: wrapper::SlicePtrs<'ctx, V>,
}

impl<'ctx, K, V, P> KeyValueSlicePtrs<'ctx, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K>,
{
    #[inline]
    #[track_caller]
    #[expect(clippy::not_unsafe_ptr_arg_deref, reason = "false positive")]
    pub fn new(context: &'ctx V::Context, keys: *const [K], values: SlicePtrs<'ctx, V>) -> Self {
        let keys_len = keys.len();
        let values_len = context.slice_ptrs_len(&values);
        assert_eq!(keys_len, values_len);

        unsafe { Self::from_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_parts(keys: *const [K], values: SlicePtrs<'ctx, V>) -> Self {
        let keys = ConstSubslicePtr::new(keys);
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub fn from_ptrs(
        context: &'ctx V::Context,
        ptrs: KeyValuePtrs<'ctx, K, V, P>,
        len: usize,
    ) -> Self {
        let (key, value) = ptrs.into_parts();
        let keys = unsafe { ConstSubslicePtr::from_parts(key, len) };
        let values = context.slice_ptrs_from_raw_parts(value, len);
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_raw_parts(keys: ConstSubslicePtr<P>, values: SlicePtrs<'ctx, V>) -> Self {
        let values = wrapper::SlicePtrs::new(values);
        Self { keys, values }
    }

    #[inline]
    pub fn into_parts(self) -> (*const [K], SlicePtrs<'ctx, V>) {
        let Self { keys, values } = self;
        (keys.as_items(), values.into_inner())
    }

    #[inline]
    pub fn into_raw_parts(self) -> (ConstSubslicePtr<P>, SlicePtrs<'ctx, V>) {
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
    pub fn cast_mut(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueMutSlicePtrs<'ctx, K, V, MutPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let keys = keys.cast_mut();
        let values = context.slice_ptrs_cast_mut(values.into_inner());
        unsafe { KeyValueMutSlicePtrs::from_raw_parts(keys, values) }
    }

    #[inline]
    pub fn into_ptrs(self, context: &'ctx V::Context) -> KeyValuePtrs<'ctx, K, V, P> {
        let Self { keys, values } = self;

        let key = keys.as_ptr();
        let value = context.slice_ptrs_as_ptrs(values.into_inner());
        KeyValuePtrs::new(key, value)
    }
}

impl<'ctx, 'a, K, V, P> KeyValueSlicePtrs<'ctx, K, V, P>
where
    V: Soa<'a> + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K>,
{
    #[inline]
    pub unsafe fn as_ref_unchecked(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueSlices<'ctx, 'a, K, V, NonNullPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let keys = unsafe { keys.cast_nonnull_unchecked() };
        let values = unsafe { context.slices_from_slice_ptrs(values.into_inner()) };
        unsafe { KeyValueSlices::from_raw_parts(keys, values) }
    }
}

impl<K, V, P> Debug for KeyValueSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K>,
    for<'ctx> SlicePtrs<'ctx, V>: Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { keys, values } = self;

        let keys = keys.as_items();
        f.debug_struct("KeyValueSlicePtrs")
            .field("keys", &keys)
            .field("values", values)
            .finish()
    }
}

impl<K, V, P> PartialEq for KeyValueSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K> + PartialEq,
    for<'ctx> SlicePtrs<'ctx, V>: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values) == other
    }
}

impl<K, V, P> Eq for KeyValueSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K> + Eq,
    for<'ctx> SlicePtrs<'ctx, V>: Eq,
{
}

impl<K, V, P> PartialOrd for KeyValueSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K> + PartialOrd,
    for<'ctx> SlicePtrs<'ctx, V>: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values).partial_cmp(&other)
    }
}

impl<K, V, P> Ord for KeyValueSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K> + Ord,
    for<'ctx> SlicePtrs<'ctx, V>: Ord,
{
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values).cmp(&other)
    }
}

impl<K, V, P> Hash for KeyValueSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K> + Hash,
    for<'ctx> SlicePtrs<'ctx, V>: Hash,
{
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        let Self { keys, values } = self;
        (keys, values).hash(state);
    }
}

impl<K, V, P> Clone for KeyValueSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K>,
{
    #[inline]
    fn clone(&self) -> Self {
        let Self { keys, ref values } = *self;

        let values = values.clone();
        Self { keys, values }
    }
}

impl<K, V, P> Copy for KeyValueSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: ConstSlicePtrAtIndex<Item = K>,
    for<'ctx> SlicePtrs<'ctx, V>: Copy,
{
}
