use gpui_kit::private::anyhow;
use std::collections::HashSet;

pub trait PreInitializer: Send + Sync + 'static + Default {
    const INITIALIZER_ID: &'static str;
    const DEPENDENCIES: &'static [&'static str];
    const PRIORITY: Option<usize> = None;

    fn init() -> anyhow::Result<()>;
}

pub(crate) trait BoxablePreInitializer: Send + Sync + 'static {
    fn init(&self) -> anyhow::Result<()>;
    fn initializer_id(&self) -> &'static str;

    fn deps(&self) -> HashSet<&'static str>;

    fn priority(&self) -> usize;

    fn can_init(&self, processed: &HashSet<&'static str>) -> bool {
        self.deps().is_subset(processed)
    }
}

impl<T: PreInitializer> BoxablePreInitializer for T {
    fn init(&self) -> anyhow::Result<()> {
        T::init()
    }

    fn initializer_id(&self) -> &'static str {
        T::INITIALIZER_ID
    }

    fn deps(&self) -> HashSet<&'static str> {
        HashSet::from_iter(T::DEPENDENCIES.iter().copied())
    }

    fn priority(&self) -> usize {
        T::PRIORITY.unwrap_or(usize::MIN)
    }
}

pub struct PreInit(#[allow(unused)] pub(crate) fn() -> Box<dyn BoxablePreInitializer>);

inventory::collect!(PreInit);

impl PreInit {
    pub const fn new<T: PreInitializer>() -> Self {
        Self(|| Box::new(T::default()))
    }
}
