//! 3D 金字塔 — UI 视图

use gpui_kit::{
    div, prelude::*, px, FontWeight, Render, Window, Context,
};
use gpui_kit::component::ActiveTheme;

pub struct Pyramid3dView;

impl Pyramid3dView {
    pub fn new() -> Self { Self }
}

impl Render for Pyramid3dView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let bg = theme.colors.background;
        let text_primary = theme.colors.foreground;
        let text_secondary = theme.colors.muted_foreground;

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .bg(bg)
            .text_color(text_primary)
            .font_family("Segoe UI, Microsoft YaHei, sans-serif")
            .gap(px(16.0))
            .child(div().text_size(px(48.0)).child("🔺"))
            .child(div().text_size(px(18.0)).font_weight(FontWeight::BOLD).child("3D 金字塔"))
            .child(div().text_size(px(13.0)).text_color(text_secondary).child("wgpu 渲染管线适配中..."))
    }
}
