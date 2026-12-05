use gpui_kit::App;
use gpui_kit::component::Theme;
use gpui_kit::private::anyhow;
use prehnite_initializer::{Initializer, register_init};
use std::borrow::Cow;

#[derive(Default)]
struct FontInitializer;
register_init!(FontInitializer);
impl Initializer for FontInitializer {
    const INITIALIZER_ID: &'static str = "font";
    const DEPENDENCIES: &'static [&'static str] = &["gpui_kit"];

    fn init(cx: &mut App) -> anyhow::Result<()> {
        cx.text_system().add_fonts(vec![
            Cow::Borrowed(
                include_bytes!("../../assets/font/Sawarabi_Gothic/SawarabiGothic-Regular.ttf")
                    .as_slice(),
            ),
            Cow::Borrowed(
                include_bytes!("../../assets/font/Roboto/Roboto-VariableFont_wdth,wght.ttf")
                    .as_slice(),
            ),
            Cow::Borrowed(
                include_bytes!("../../assets/font/Roboto/Roboto-Italic-VariableFont_wdth,wght.ttf")
                    .as_slice(),
            ),
        ])?;
        Theme::update(cx, |_theme| {
            //TODO: フォントを設定する
            // "Hiragino Sans", "Yu Gothic", Roboto, "Segoe UI", "Sawarabi Gothic", sans-serif
        });
        Ok(())
    }
}
