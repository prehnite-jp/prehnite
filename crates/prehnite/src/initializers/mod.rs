use gpui_kit::App;
use prehnite_initializer::{Initializer, register_init};

mod font;
mod i18n;
mod logger;

#[derive(Default)]
struct GpuiTokioBridgeInitializer;
register_init!(GpuiTokioBridgeInitializer);
impl Initializer for GpuiTokioBridgeInitializer {
    const INITIALIZER_ID: &'static str = "gpui_tokio_bridge";
    const DEPENDENCIES: &'static [&'static str] = &[];

    fn init(cx: &mut App) -> anyhow::Result<()> {
        gpui_tokio_bridge::init(cx);
        Ok(())
    }
}

#[derive(Default)]
struct GpuiKitInitializer;
register_init!(GpuiKitInitializer);
impl Initializer for GpuiKitInitializer {
    const INITIALIZER_ID: &'static str = "gpui_kit";
    const DEPENDENCIES: &'static [&'static str] = &[];

    fn init(cx: &mut App) -> anyhow::Result<()> {
        gpui_kit::init(cx);
        Ok(())
    }
}
