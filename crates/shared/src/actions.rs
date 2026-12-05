use gpui_kit::{App, actions};
use prehnite_initializer::{Initializer, register_init};

actions!(prehnite, [Exit]);

impl Exit {
    fn handle(&self, cx: &mut App) {
        cx.shutdown();
        cx.quit();
    }
}

#[derive(Default)]
struct SharedActionInitializer;
register_init!(SharedActionInitializer);
impl Initializer for SharedActionInitializer {
    const INITIALIZER_ID: &'static str = "shared_action";
    const DEPENDENCIES: &'static [&'static str] = &["gpui_kit"];

    fn init(cx: &mut App) -> prehnite_initializer::anyhow::Result<()> {
        cx.on_action(Exit::handle);
        Ok(())
    }
}
