#[cfg(feature = "init")]
pub(crate) mod init;
#[cfg(feature = "pre_init")]
pub(crate) mod pre_init;

#[cfg(feature = "initializing")]
pub(crate) mod initializing;

pub use anyhow;
#[cfg(feature = "init")]
pub use init::{Init, Initializer};
pub use inventory;
#[cfg(feature = "pre_init")]
pub use pre_init::{PreInit, PreInitializer};
use std::marker::PhantomData;

#[macro_export]
#[cfg(feature = "init")]
macro_rules! register_init {
    ($initializer:ty) => {
        $crate::inventory::submit! { $crate::Init::new::<$initializer>() }
    };
}

#[macro_export]
#[cfg(feature = "pre_init")]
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
