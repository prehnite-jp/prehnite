use crate::constant::APPLICATION_NAME;
use std::fs::create_dir_all;
use std::path::PathBuf;
use tracing_unwrap::OptionExt;

trait JoinAppBasePath {
    fn join_app_base_path(self) -> PathBuf;
}

impl JoinAppBasePath for PathBuf {
    fn join_app_base_path(self) -> PathBuf {
        self.join("jp.prehnite").join(APPLICATION_NAME)
    }
}

#[cfg(feature = "initializer")]
#[derive(Default)]
struct PathInitializer;

#[cfg(feature = "initializer")]
prehnite_initializer::register_pre_init!(PathInitializer);

macro_rules! define_path {
    ($($name:ident $body:block)*) => {
        #[cfg(feature = "initializer")]
        impl prehnite_initializer::PreInitializer for PathInitializer {
            const INITIALIZER_ID: &'static str = "path";
            const DEPENDENCIES: &'static [&'static str] = &[];

            fn init() -> gpui_kit::Result<()> {
                $(
                create_dir_all($name())?;
                )*
                Ok(())
            }
        }
        $(
        pub fn $name ()->PathBuf {
            $body
        }
        )*
    };
}

define_path!(
    app_local_dir {
        dirs::data_local_dir()
            .expect_or_log("data_local_dir is not set")
            .join_app_base_path()
    }
    app_dir {
        dirs::data_dir()
            .expect_or_log("data_dir is not set")
            .join_app_base_path()
    }
    log_dir {
        app_local_dir().join("logs")
    }
    cache_dir {
        app_local_dir().join("caches")
    }
    index_cache_dir {
        cache_dir().join("index")
    }
    prehnite_docs_dir {
        dirs::document_dir().expect_or_log("document_dir is not set").join("Prehnite Projects")
    }
);
