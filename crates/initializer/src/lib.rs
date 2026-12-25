pub(crate) mod init;
pub(crate) mod pre_init;
pub(crate) mod initializing;

pub use anyhow;
pub use init::{Init, Initializer};
pub use pre_init::{PreInit, PreInitializer};
use std::marker::PhantomData;

pub use inventory;

#[macro_export]
macro_rules! register_init {
    ($initializer:ty) => {
        $crate::inventory::submit! { $crate::Init::new::<$initializer>() }
    };
}

#[macro_export]
macro_rules! register_pre_init {
    ($initializer:ty) => {
        $crate::inventory::submit! { $crate::PreInit::new::<$initializer>() }
    };
}

#[derive(Default)]
struct Inner<T>(PhantomData<T>);

impl<T> Inner<T> {
    fn new() -> Self {
        Self(PhantomData::default())
    }
}
