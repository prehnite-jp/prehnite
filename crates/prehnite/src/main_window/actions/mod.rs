use gpui_kit::{App, AsyncWindowContext, Window, actions};
use prehnite_data::manager::{DataManager, DataManagerStore};
use std::fs::remove_file;
use std::path::PathBuf;
use tracing_unwrap::ResultExt;

actions!(
    prehnite,
    [
        NewDocument,
        NewTag,
        NewBinder,
        Settings
    ]
);
