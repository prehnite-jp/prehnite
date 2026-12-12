use gpui_kit::{img, svg, App, Image, ImageFormat, Img, IntoElement, RenderOnce, Styled, StyledImage, Svg, Window, ObjectFit};
use std::sync::{Arc, LazyLock};

pub struct PrehniteAppIcon;

impl PrehniteAppIcon {
    pub fn new() -> Img {
        static IMG: LazyLock<Arc<Image>> = LazyLock::new(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../assets/icon.png").to_vec(),
            ))
        });
        img(IMG.clone()).object_fit(ObjectFit::Contain)
    }
}
