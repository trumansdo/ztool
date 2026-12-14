//! gpui-tool — 综合工具集（gpui-kit 版）
//!
//! 基于 gpui-kit 桌面应用框架的多功能工具。
//! 从 gui_tool（iced 版）迁移而来。

mod app;
mod features;
mod settings;
mod service;

use gpui_kit::*;
use gpui_kit::component::TitleBar;
use app::AppRoot;

fn main() {
    application().with_assets(gpui_kit::assets::AllAssets::new("")).run(|cx: &mut App| {
        gpui_component::init(cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(100.0), px(100.0)),
                    size(px(1000.0), px(700.0)),
                ))),
                window_decorations: Some(WindowDecorations::Client),
                ..TitleBar::window_options()
            },
            |_window, cx| cx.new(|cx| AppRoot::new(cx)),
        )
        .expect("failed to open window");
    });
}
