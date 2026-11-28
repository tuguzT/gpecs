use core::{
    cmp,
    fmt::{self, Debug},
    hash::{self, Hash},
    mem,
};

use gpecs_ptr::slice::{ConstPtr, MutSlicePtrAtIndex, MutSubslicePtr, NonNullPtr};
use gpecs_soa::{
    traits::{SliceMutPtrs, Soa, SoaContext, SoaRaw, SoaRawContext},
    wrapper,
};

use crate::{KeyValueMutPtrs, KeyValueMutSlices, KeyValuePtrs, KeyValueSlicePtrs, KeyValueSlices};

pub struct KeyValueMutSlicePtrs<'ctx, K, V, P = *mut K>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K>,
{
    keys: MutSubslicePtr<P>,
    values: wrapper::SliceMutPtrs<'ctx, V>,
}

impl<'ctx, K, V, P> KeyValueMutSlicePtrs<'ctx, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K>,
{
    #[inline]
    #[track_caller]
    #[expect(clippy::not_unsafe_ptr_arg_deref, reason = "false positive")]
    pub fn new(context: &'ctx V::Context, keys: *mut [K], values: SliceMutPtrs<'ctx, V>) -> Self {
        let keys_len = keys.len();
        let values_len = context.mut_slice_ptrs_len(&values);
        assert_eq!(keys_len, values_len);

        unsafe { Self::from_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_parts(keys: *mut [K], values: SliceMutPtrs<'ctx, V>) -> Self {
        let keys = MutSubslicePtr::new(keys);
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub fn from_ptrs(
        context: &'ctx V::Context,
        ptrs: KeyValueMutPtrs<'ctx, K, V, P>,
        len: usize,
    ) -> Self {
        let (key, value) = ptrs.into_parts();
        let keys = unsafe { MutSubslicePtr::from_parts(key, len) };
        let values = context.mut_slice_ptrs_from_raw_parts(value, len);
        unsafe { Self::from_raw_parts(keys, values) }
    }

    #[inline]
    pub unsafe fn from_raw_parts(keys: MutSubslicePtr<P>, values: SliceMutPtrs<'ctx, V>) -> Self {
        let values = wrapper::SliceMutPtrs::new(values);
        Self { keys, values }
    }

    #[inline]
    pub fn into_parts(self) -> (*mut [K], SliceMutPtrs<'ctx, V>) {
        let Self { keys, values } = self;
        (keys.as_mut_items(), values.into_inner())
    }

    #[inline]
    pub fn into_raw_parts(self) -> (MutSubslicePtr<P>, SliceMutPtrs<'ctx, V>) {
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
    pub fn cast_const(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueSlicePtrs<'ctx, K, V, ConstPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let keys = keys.cast_const();
        let values = context.slice_ptrs_cast_const(values.into_inner());
        unsafe { KeyValueSlicePtrs::from_raw_parts(keys, values) }
    }

    #[inline]
    pub fn into_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValuePtrs<'ctx, K, V, ConstPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let key = keys.as_ptr().cast_const();
        let value = context.mut_slice_ptrs_as_ptrs(values.into_inner());
        KeyValuePtrs::new(key, value)
    }

    #[inline]
    pub fn into_mut_ptrs(self, context: &'ctx V::Context) -> KeyValueMutPtrs<'ctx, K, V, P> {
        let Self { keys, values } = self;

        let key = keys.as_ptr();
        let value = context.mut_slice_ptrs_as_mut_ptrs(values.into_inner());
        KeyValueMutPtrs::new(key, value)
    }

    #[inline]
    pub unsafe fn drop_in_place(self, context: &V::Context) {
        let Self { keys, values } = self;

        if mem::needs_drop::<K>() {
            for i in 0..keys.len() {
                unsafe { keys.as_ptr().add(i).drop_in_place() }
            }
        }
        unsafe { context.slices_drop_in_place(values.into_inner()) }
    }
}

impl<'ctx, 'a, K, V, P> KeyValueMutSlicePtrs<'ctx, K, V, P>
where
    V: Soa<'a> + ?Sized,
    P: MutSlicePtrAtIndex<Item = K>,
{
    #[inline]
    pub unsafe fn as_ref_unchecked(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueSlices<'ctx, 'a, K, V, NonNullPtr<P::Ptrs>> {
        unsafe { self.cast_const(context).as_ref_unchecked(context) }
    }

    #[inline]
    pub unsafe fn as_mut_unchecked(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueMutSlices<'ctx, 'a, K, V, NonNullPtr<P::Ptrs>> {
        let Self { keys, values } = self;

        let keys = unsafe { keys.cast_nonnull_unchecked() };
        let values = unsafe { context.mut_slices_from_mut_slice_ptrs(values.into_inner()) };
        unsafe { KeyValueMutSlices::from_raw_parts(keys, values) }
    }
}

impl<K, V, P> Debug for KeyValueMutSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K>,
    for<'ctx> SliceMutPtrs<'ctx, V>: Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { keys, values } = self;

        let keys = keys.as_mut_items();
        f.debug_struct("KeyValueMutSlicePtrs")
            .field("keys", &keys)
            .field("values", values)
            .finish()
    }
}

impl<K, V, P> PartialEq for KeyValueMutSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K> + PartialEq,
    for<'ctx> SliceMutPtrs<'ctx, V>: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values) == other
    }
}

impl<K, V, P> Eq for KeyValueMutSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K> + Eq,
    for<'ctx> SliceMutPtrs<'ctx, V>: Eq,
{
}

impl<K, V, P> PartialOrd for KeyValueMutSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K> + PartialOrd,
    for<'ctx> SliceMutPtrs<'ctx, V>: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values).partial_cmp(&other)
    }
}

impl<K, V, P> Ord for KeyValueMutSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K> + Ord,
    for<'ctx> SliceMutPtrs<'ctx, V>: Ord,
{
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        let Self { keys, values } = self;

        let other = (&other.keys, &other.values);
        (keys, values).cmp(&other)
    }
}

impl<K, V, P> Hash for KeyValueMutSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K> + Hash,
    for<'ctx> SliceMutPtrs<'ctx, V>: Hash,
{
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        let Self { keys, values } = self;
        (keys, values).hash(state);
    }
}

impl<K, V, P> Clone for KeyValueMutSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K>,
{
    #[inline]
    fn clone(&self) -> Self {
        let Self { keys, ref values } = *self;

        let values = values.clone();
        Self { keys, values }
    }
}

impl<K, V, P> Copy for KeyValueMutSlicePtrs<'_, K, V, P>
where
    V: SoaRaw + ?Sized,
    P: MutSlicePtrAtIndex<Item = K>,
    for<'ctx> SliceMutPtrs<'ctx, V>: Copy,
{
}
