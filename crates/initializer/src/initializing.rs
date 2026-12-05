use crate::{Init, PreInit};
use gpui_kit::App;
use std::collections::HashSet;
use std::sync::{LazyLock, RwLock};
use tracing::{debug, error, trace};
use tracing_unwrap::ResultExt;

static INITIALIZED: LazyLock<RwLock<HashSet<&'static str>>> = LazyLock::new(Default::default);

impl PreInit {
    pub fn execute() {
        let mut queue: Vec<_> = inventory::iter::<PreInit>.into_iter().collect();
        queue.sort_by(|a, b| a.0().priority().cmp(&b.0().priority()));
        while let Some(init) = queue.pop() {
            let i = init.0();
            let id = i.initializer_id();
            if i.can_init(&INITIALIZED.read().unwrap_or_log()) {
                i.init()
                    .expect_or_log(&format!("failed to execute pre-initializer. (id: {})", id));
                debug!("initialized: {}", id);
                INITIALIZED.write().unwrap_or_log().insert(id);
            } else {
                if queue.is_empty() {
                    error!(
                        "Invalid initializer dependencies. (id: {}) deps: {:?} initialized: {:?}",
                        id,
                        i.deps(),
                        INITIALIZED.read().unwrap()
                    );
                    panic!()
                }
                trace!("skipped: {}", id);
                queue.insert(0, init);
            }
        }
        debug!("initialized: {:?}", INITIALIZED.read().unwrap());
    }
}

impl Init {
    pub fn execute(cx: &mut App) {
        let mut queue: Vec<_> = inventory::iter::<Init>.into_iter().collect();
        queue.sort_by(|a, b| a.0().priority().cmp(&b.0().priority()));
        while let Some(init) = queue.pop() {
            let i = init.0();
            let id = i.initializer_id();
            if i.can_init(&INITIALIZED.read().unwrap_or_log()) {
                i.init(cx)
                    .expect_or_log(&format!("failed to execute initializer. (id: {})", id));
                debug!("initialized: {}", id);
                INITIALIZED.write().unwrap_or_log().insert(id);
            } else {
                if queue.is_empty() {
                    error!(
                        "Invalid initializer dependencies. (id: {}) deps: {:?} initialized: {:?}",
                        id,
                        i.deps(),
                        INITIALIZED.read().unwrap()
                    );
                    panic!()
                }
                trace!("skipped: {}", id);
                queue.insert(0, init);
            }
        }
        debug!("initialized: {:?}", INITIALIZED.read().unwrap());
    }
}
