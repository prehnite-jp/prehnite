#[cfg(not(debug_assertions))]
pub const APPLICATION_NAME: &'static str = "prehnite";
#[cfg(debug_assertions)]
pub const APPLICATION_NAME: &'static str = concat!("prehnite-v", env!("CARGO_PKG_VERSION"));
