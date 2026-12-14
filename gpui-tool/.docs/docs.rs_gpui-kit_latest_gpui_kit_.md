# gpui_kit - Rust

> 来源: https://docs.rs/gpui-kit/latest/gpui_kit/
> HTTP 状态: 200
> 模式: static_http
> 字符数: 2545

---

GPUI Kit: one dependency for building desktop applications with GPUI.

GPUI itself is published as a family of `gpui-pre-*` crates that move together. This crate depends on the matching set for you, so an application lists `gpui-kit` alone. `use gpui_kit::*;` is GPUI, and each layer is reachable by name:

| Path                                                                                                                         | Crate             | Feature          |
| ---------------------------------------------------------------------------------------------------------------------------- | ----------------- | ---------------- |
| `gpui_kit::*`                                                                                                                | `gpui`            | always           |
| `platform`                                                                                                                   | `gpui_platform`   | desktop / web    |
| [`base`](https://docs.rs/gpui-base/0.10.0/x86_64-unknown-linux-gnu/gpui_base/index.html "mod gpui_base")                     | `gpui-base`       | always           |
| [`component`](https://docs.rs/gpui-component/0.10.0/x86_64-unknown-linux-gnu/gpui_component/index.html "mod gpui_component") | `gpui-component`  | `component` (on) |
| [`assets`](https://docs.rs/gpui-kit-assets/0.10.0/x86_64-unknown-linux-gnu/gpui_kit_assets/index.html "mod gpui_kit_assets") | `gpui-kit-assets` | `assets` (on)    |

On desktop and web, `application` opens the platform. Mobile applications supply their backend to `Application::with_platform`. [`init`](https://docs.rs/gpui-kit/latest/gpui_kit/fn.init.html "fn gpui_kit::init") initializes the enabled layers:

```
use gpui_kit::{component::label::Label, *};

actions!(hello, [Quit]);

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(Label::new("Hello, World!"))
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Hello))
            .expect("failed to open window");
    });
}
```

Enable `gpui-fast` to select GPUI Fast for the core, platform, and enabled layers without changing imports. Upstream remains the default backend.

See [`component`](https://docs.rs/gpui-component/0.10.0/x86_64-unknown-linux-gnu/gpui_component/index.html "mod gpui_component") for the same program with the styled component library.