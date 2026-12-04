use gpui_kit::App;
use std::collections::HashSet;

pub trait Initializer: Send + Sync + 'static + Default {
    const INITIALIZER_ID: &'static str;
    const DEPENDENCIES: &'static [&'static str];

    fn init(cx: &mut App) -> anyhow::Result<()>;
}

pub(crate) trait BoxableInitializer: Send + Sync + 'static {
    fn init(&self, cx: &mut App) -> anyhow::Result<()>;

    fn initializer_id(&self) -> &'static str;

    fn deps(&self) -> HashSet<&'static str>;

    fn can_init(&self, processed: &HashSet<&'static str>) -> bool {
        self.deps().is_subset(processed)
    }
}

impl<T: Initializer> BoxableInitializer for T {
    fn init(&self, cx: &mut App) -> anyhow::Result<()> {
        T::init(cx)
    }

    fn initializer_id(&self) -> &'static str {
        T::INITIALIZER_ID
    }

    fn deps(&self) -> HashSet<&'static str> {
        HashSet::from_iter(T::DEPENDENCIES.iter().copied())
    }
}

pub struct Init(#[allow(unused)] pub(crate) fn() -> Box<dyn BoxableInitializer>);

inventory::collect!(Init);

impl Init {
    pub const fn new<T: Initializer>() -> Self {
        Self(|| Box::new(T::default()))
    }
}
