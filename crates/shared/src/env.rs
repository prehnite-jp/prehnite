#![doc = "使用する環境変数のキー"]

#[derive(strum::IntoStaticStr, Clone, Copy, strum::Display, strum::AsRefStr)]
pub enum EnvKey {
    #[strum(serialize = "PREHNITE_LOG")]
    Log,
}

impl EnvKey {
    pub fn key(&self) -> &'static str {
        self.into()
    }
}
