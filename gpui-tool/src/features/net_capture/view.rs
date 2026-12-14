//! 网络抓包工具 — UI 视图

use gpui_kit::{
    div, prelude::*, px, ClickEvent, Context, Entity, FontWeight, Render, Window,
    component::{
        button::{Button, ButtonVariants},
        resizable::{resizable_panel, v_resizable, ResizableState},
    },
};
use gpui_kit::component::ActiveTheme;
use gpui_component::scroll::ScrollableElement;

use super::parser::{self, PacketInfo};

pub struct NetCaptureView {
    packets: Vec<PacketInfo>,
    capturing: bool,
    resizable_state: Option<Entity<ResizableState>>,
    status: String,
}

impl NetCaptureView {
    pub fn new() -> Self {
        Self { packets: Vec::new(), capturing: false, resizable_state: None, status: "就绪".into() }
    }

    fn start_capture(&mut self) {
        self.capturing = true;
        self.status = "抓包中... (功能开发中)".into();
    }

    fn stop_capture(&mut self) {
        self.capturing = false;
        self.status = format!("已停止: {} 个数据包", self.packets.len());
    }

    fn clear(&mut self) {
        self.packets.clear();
        self.status = "已清空".into();
    }
}

impl Render for NetCaptureView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let bg = theme.colors.background;
        let border = theme.colors.border;
        let text_primary = theme.colors.foreground;
        let text_secondary = theme.colors.muted_foreground;

        let capturing = self.capturing;
        let status = self.status.clone();

        // 懒初始化
        if self.resizable_state.is_none() {
            self.resizable_state = Some(cx.new(|_| ResizableState::default()));
        }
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
            // 标题
            .child(div().text_size(px(18.0)).font_weight(FontWeight::BOLD).child("网络抓包"))
            .child(
                v_resizable("capture-split")
                    .with_state(&resizable_state)
                    // ── 控制区 ──
                    .child(
                        resizable_panel()
                            .size(px(60.0))
                            .min_size(px(50.0))
                            .child(
                                div()
                                    .flex()
                                    .gap(px(8.0))
                                    .child(
                                        if capturing {
                                            Button::new("btn-stop").danger().label("停止")
                                                .on_click(cx.listener(|this: &mut NetCaptureView, _: &ClickEvent, _window: &mut Window, cx: &mut Context<NetCaptureView>| {
                                                    this.stop_capture();
                                                    cx.notify();
                                                }))
                                        } else {
                                            Button::new("btn-start").primary().label("开始")
                                                .on_click(cx.listener(|this: &mut NetCaptureView, _: &ClickEvent, _window: &mut Window, cx: &mut Context<NetCaptureView>| {
                                                    this.start_capture();
                                                    cx.notify();
                                                }))
                                        },
                                    )
                                    .child(
                                        Button::new("btn-clear").ghost().label("清空")
                                            .on_click(cx.listener(|this: &mut NetCaptureView, _: &ClickEvent, _window: &mut Window, cx: &mut Context<NetCaptureView>| {
                                                this.clear();
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    // ── 数据包列表 ──
                    .child(
                        resizable_panel()
                            .min_size(px(100.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("数据包"))
                                    .child(
                                        div()
                                            .flex_1()
                                            .bg(bg)
                                            .rounded(px(6.0))
                                            .border_1()
                                            .border_color(border)
                                            .p(px(10.0))
                                            .overflow_y_scrollbar()
                                            .children(self.packets.iter().map(|p| {
                                                div()
                                                    .text_size(px(13.0))
                                                    .font_family("Consolas, monospace")
                                                    .child(parser::format_packet_info(p))
                                            })),
                                    )
                                    // 状态
                                    .child(div().text_size(px(12.0)).text_color(text_secondary).child(status)),
                            ),
                    ),
            )
    }
}
