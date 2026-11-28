use core::{
    cmp,
    fmt::{self, Debug},
    hash::{self, Hash},
    marker::PhantomData,
};

use gpecs_ptr::slice::{ConstPtr, MutPtr, NonNullSlicePtrAtIndex};
use gpecs_soa::{
    traits::{RefsMut, Soa, SoaContext, SoaOwned},
    wrapper,
};

use crate::{KeyValueMutPtrs, KeyValueNonNullPtrs, KeyValuePtrs, KeyValueRefs};

pub struct KeyValueMutRefs<'ctx, 'a, K, V, P = *mut K>
where
    V: Soa<'a> + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
{
    key: P,
    value: wrapper::RefsMut<'ctx, 'a, V>,
    marker: PhantomData<&'a mut K>,
}

impl<'ctx, 'a, K, V, P> KeyValueMutRefs<'ctx, 'a, K, V, P>
where
    V: Soa<'a> + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
{
    #[inline]
    pub fn new(key: &'a mut K, value: RefsMut<'ctx, 'a, V>) -> Self {
        let key = P::from_mut(key);
        unsafe { Self::from_parts(key, value) }
    }

    #[inline]
    pub unsafe fn from_parts(key: P, value: RefsMut<'ctx, 'a, V>) -> Self {
        let value = wrapper::RefsMut::new(value);
        let marker = PhantomData;
        Self { key, value, marker }
    }

    #[inline]
    pub fn into_parts(self) -> (&'a mut K, RefsMut<'ctx, 'a, V>) {
        let Self { key, value, .. } = self;

        let key = unsafe { key.as_mut() };
        (key, value.into_inner())
    }

    #[inline]
    pub fn into_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValuePtrs<'ctx, K, V, ConstPtr<P::Ptrs>> {
        let Self { key, value, .. } = self;

        let key = key.cast_const();
        let value = context.mut_refs_as_ptrs(value.into_inner());
        KeyValuePtrs::new(key, value)
    }

    #[inline]
    pub fn into_mut_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueMutPtrs<'ctx, K, V, MutPtr<P::Ptrs>> {
        let Self { key, value, .. } = self;

        let key = key.cast_mut();
        let value = context.mut_refs_as_mut_ptrs(value.into_inner());
        KeyValueMutPtrs::new(key, value)
    }

    #[inline]
    pub fn into_nonnull_ptrs(
        self,
        context: &'ctx V::Context,
    ) -> KeyValueNonNullPtrs<'ctx, K, V, P> {
        let Self { key, value, .. } = self;

        let value = context.mut_refs_as_nonnull_ptrs(value.into_inner());
        KeyValueNonNullPtrs::new(key, value)
    }

    #[inline]
    pub fn into_refs(self, context: &'ctx V::Context) -> KeyValueRefs<'ctx, 'a, K, V, P> {
        let Self { key, value, .. } = self;

        let value = context.mut_refs_as_refs(value.into_inner());
        unsafe { KeyValueRefs::from_parts(key, value) }
    }
}

impl<K, V, P> Debug for KeyValueMutRefs<'_, '_, K, V, P>
where
    K: Debug,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> RefsMut<'ctx, 'a, V>: Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { key, value, .. } = self;

        let key = unsafe { key.as_mut() };
        f.debug_struct("KeyValueMutRefs")
            .field("key", key)
            .field("value", value)
            .finish()
    }
}

impl<K, V, P> PartialEq for KeyValueMutRefs<'_, '_, K, V, P>
where
    K: PartialEq,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> RefsMut<'ctx, 'a, V>: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        let Self { key, value, .. } = self;

        let key = unsafe { key.as_mut() };
        let other_key = unsafe { other.key.as_mut() };

        let other = (other_key, &other.value);
        (key, value) == other
    }
}

impl<K, V, P> Eq for KeyValueMutRefs<'_, '_, K, V, P>
where
    K: Eq,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> RefsMut<'ctx, 'a, V>: Eq,
{
}

impl<K, V, P> PartialOrd for KeyValueMutRefs<'_, '_, K, V, P>
where
    K: PartialOrd,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> RefsMut<'ctx, 'a, V>: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        let Self { key, value, .. } = self;

        let key = unsafe { key.as_mut() };
        let other_key = unsafe { other.key.as_mut() };

        let other = (other_key, &other.value);
        (key, value).partial_cmp(&other)
    }
}

impl<K, V, P> Ord for KeyValueMutRefs<'_, '_, K, V, P>
where
    K: Ord,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> RefsMut<'ctx, 'a, V>: Ord,
{
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        let Self { key, value, .. } = self;

        let key = unsafe { key.as_mut() };
        let other_key = unsafe { other.key.as_mut() };

        let other = (other_key, &other.value);
        (key, value).cmp(&other)
    }
}

impl<K, V, P> Hash for KeyValueMutRefs<'_, '_, K, V, P>
where
    K: Hash,
    V: SoaOwned + ?Sized,
    P: NonNullSlicePtrAtIndex<Item = K>,
    for<'ctx, 'a> RefsMut<'ctx, 'a, V>: Hash,
{
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        let Self { key, value, .. } = self;

        let key = unsafe { key.as_mut() };
        (key, value).hash(state);
    }
}
