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

#[macro_export]
#[cfg(feature = "init")]
macro_rules! register_init {
    ($initializer:ty) => {
        ::prehnite_initializer::inventory::submit! { ::prehnite_initializer::Init::new::<$initializer>() }
    };
}

#[macro_export]
#[cfg(feature = "pre_init")]
macro_rules! register_pre_init {
    ($initializer:ty) => {
        ::prehnite_initializer::inventory::submit! { ::prehnite_initializer::PreInit::new::<$initializer>() }
    };
}
