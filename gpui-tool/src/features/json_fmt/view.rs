//! JSON 格式化工具 — UI 视图（使用 gpui Input 组件）

use gpui_kit::{
    div, prelude::*, px, ClickEvent, Context, Entity, FontWeight, Render, Window,
    component::{
        button::{Button, ButtonVariants},
        resizable::{resizable_panel, v_resizable, ResizableState},
    },
};
use gpui_kit::component::ActiveTheme;
use gpui_component::input::Textarea;
use gpui_component::scroll::ScrollableElement;
use gpui_base::input::TextareaState;

pub struct JsonFmtView {
    input_state: Option<gpui_kit::Entity<TextareaState>>,
    resizable_state: Option<Entity<ResizableState>>,
    output: String,
    error: Option<String>,
    status: String,
}

impl JsonFmtView {
    pub fn new() -> Self {
        Self { input_state: None, resizable_state: None, output: String::new(), error: None, status: "就绪".into() }
    }

    fn format(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input_state.as_ref()
            .map(|s| s.read(cx).text().to_string())
            .unwrap_or_default();
        match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(v) => {
                self.output = serde_json::to_string_pretty(&v).unwrap_or_default();
                self.error = None;
                self.status = "格式化完成".into();
            }
            Err(e) => {
                self.error = Some(format!("JSON 解析错误: {}", e));
                self.status = "格式化失败".into();
            }
        }
    }

    fn copy_output(&mut self) {
        if !self.output.is_empty() {
            let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(self.output.clone()));
            self.status = "已复制到剪贴板".into();
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ref state) = self.input_state {
            state.update(cx, |s, cx| s.set_value("", window, cx));
        }
        self.output.clear();
        self.error = None;
        self.status = "已清空".into();
    }
}

impl Render for JsonFmtView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 懒初始化 InputState
        if self.input_state.is_none() {
            let state = cx.new(|cx| {
                let s = TextareaState::new(window, cx).auto_grow(6, 20);
                s
            });
            self.input_state = Some(state);
        }
        if self.resizable_state.is_none() {
            self.resizable_state = Some(cx.new(|_| ResizableState::default()));
        }

        let theme = cx.theme();
        let bg = theme.colors.background;
        let border = theme.colors.border;
        let text_primary = theme.colors.foreground;
        let text_secondary = theme.colors.muted_foreground;
        let error_c = theme.colors.danger;

        let output = self.output.clone();
        let error = self.error.clone();
        let status = self.status.clone();
        let resizable_state = self.resizable_state.clone().unwrap();

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(bg)
            .text_color(text_primary)
            .font_family("Segoe UI, Microsoft YaHei, sans-serif")
            .p(px(16.0))
            .gap(px(12.0))
            .overflow_hidden()
            // 标题
            .child(div().text_size(px(18.0)).font_weight(FontWeight::BOLD).child("JSON 格式化"))
            .child(
                v_resizable("json-split")
                    .with_state(&resizable_state)
                    // ── 输入区 ──
                    .child(
                        resizable_panel()
                            .size(px(200.0))
                            .min_size(px(120.0))
                            .child(
                                div()
                                    .w_full()
                                    .min_w(px(0.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("输入 JSON"))
                                    .child(Textarea::new(self.input_state.as_ref().unwrap()).w_full().min_w_0()),
                            ),
                    )
                    // ── 输出区 ──
                    .child(
                        resizable_panel()
                            .min_size(px(100.0))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    // 按钮行
                                    .child(
                                        div()
                                            .flex()
                                            .gap(px(8.0))
                                            .child(
                                                Button::new("btn-format").primary().label("格式化")
                                                    .on_click(cx.listener(move |this: &mut JsonFmtView, _: &ClickEvent, window: &mut Window, cx: &mut Context<JsonFmtView>| {
                                                        this.format(window, cx);
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                Button::new("btn-copy").secondary().label("复制结果")
                                                    .on_click(cx.listener(|this: &mut JsonFmtView, _: &ClickEvent, _window: &mut Window, cx: &mut Context<JsonFmtView>| {
                                                        this.copy_output();
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                Button::new("btn-clear").ghost().label("清空")
                                                    .on_click(cx.listener(move |this: &mut JsonFmtView, _: &ClickEvent, window: &mut Window, cx: &mut Context<JsonFmtView>| {
                                                        this.clear(window, cx);
                                                        cx.notify();
                                                    })),
                                            ),
                                    )
                                    // 错误
                                    .when(error.is_some(), |d| {
                                        d.child(div().text_size(px(12.0)).text_color(error_c).child(error.clone().unwrap()))
                                    })
                                    // 输出内容
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_h_0()
                                            .bg(bg)
                                            .rounded(px(6.0))
                                            .border_1()
                                            .border_color(border)
                                            .p(px(10.0))
                                            .text_size(px(13.0))
                                            .font_family("Consolas, monospace")
                                            .overflow_y_scrollbar()
                                            .child(if output.is_empty() { "格式化结果将显示在这里...".to_string() } else { output.clone() }),
                                    )
                                    // 状态
                                    .child(div().text_size(px(12.0)).text_color(text_secondary).child(status)),
                            ),
                    ),
            )
    }
}
