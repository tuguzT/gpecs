pub use self::{
    prim::CoreSlicePtrsAtIndex,
    subslice::{ConstSubslicePtr, MutSubslicePtr, NonNullSubslicePtr},
    traits::{
        ConstPtr, ConstSlicePtrAtIndex, MutPtr, MutSlicePtrAtIndex, NonNullPtr,
        NonNullSlicePtrAtIndex, PtrsItem, SlicePtrAtIndex, SlicePtrsAtIndex,
    },
};

mod prim;
mod subslice;
mod traits;
