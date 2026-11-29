# gpui-tokio-bridge

Tokio bridge for GPUI - allows running tokio async tasks within GPUI context.

## Usage

```rust
use gpui_tokio_bridge::{init, Tokio};

// Initialize in your app setup
fn main() {
    gpui::Application::new().run(|cx| {
        init(cx);
        // ...
    });
}

// Spawn tokio tasks from GPUI context
impl MyComponent {
    fn fetch_data(&mut self, cx: &mut Context<Self>) {
        Tokio::spawn(cx, async {
            // Your async code here
            reqwest::get("https://api.example.com").await
        })
        .detach();
    }
}
```

## Credits

Based on [gpui_tokio](https://github.com/zed-industries/zed/blob/af6385a29355dd2859e9751ebd76e418dd6a249a/crates/gpui_tokio/src/gpui_tokio.rs) from Zed Industries.

## License

Apache-2.0
