//! 端口扫描工具 — UI 视图（使用 gpui Input 组件）

use gpui_kit::{
    div, prelude::*, px, ClickEvent, Context, Entity, FontWeight, Render, Window,
    component::{
        button::{Button, ButtonVariants},
        resizable::{resizable_panel, v_resizable, ResizableState},
    },
};
use gpui_kit::component::ActiveTheme;
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;
use gpui_base::input::InputState;

use super::scan::{self, PortInfo};

pub struct NetPortScanView {
    host_state: Option<gpui_kit::Entity<InputState>>,
    ports_state: Option<gpui_kit::Entity<InputState>>,
    resizable_state: Option<Entity<ResizableState>>,
    results: Vec<PortInfo>,
    scanning: bool,
    status: String,
}

impl NetPortScanView {
    pub fn new() -> Self {
        Self {
            host_state: None,
            ports_state: None,
            resizable_state: None,
            results: Vec::new(),
            scanning: false,
            status: "就绪".into(),
        }
    }

    fn get_host(&self, cx: &mut Context<Self>) -> String {
        self.host_state.as_ref().map(|s| s.read(cx).text().to_string()).unwrap_or_default()
    }

    fn get_ports(&self, cx: &mut Context<Self>) -> String {
        self.ports_state.as_ref().map(|s| s.read(cx).text().to_string()).unwrap_or_default()
    }

    fn start_scan(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.scanning { return; }
        self.scanning = true;
        self.results.clear();
        self.status = "扫描中...".into();

        let ports: Vec<u16> = self.get_ports(cx)
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();

        let ip: std::net::Ipv4Addr = match self.get_host(cx).parse() {
            Ok(ip) => ip,
            Err(e) => {
                self.status = format!("无效 IP: {}", e);
                self.scanning = false;
                return;
            }
        };

        let results = scan::connect_scan_host(ip, &ports, |_info| {});
        self.results = results;
        self.scanning = false;
        self.status = format!("完成: {} 个端口", self.results.len());
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ref s) = self.host_state { s.update(cx, |s, cx| s.set_value("", window, cx)); }
        if let Some(ref s) = self.ports_state { s.update(cx, |s, cx| s.set_value("", window, cx)); }
        self.results.clear();
        self.status = "已清空".into();
    }
}

impl Render for NetPortScanView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 懒初始化
        if self.host_state.is_none() {
            let s = cx.new(|cx| { let mut s = InputState::new(window, cx); s.set_value("127.0.0.1", window, cx); s });
            self.host_state = Some(s);
        }
        if self.ports_state.is_none() {
            let s = cx.new(|cx| { let mut s = InputState::new(window, cx); s.set_value("80,443,8080,3306,6379,22", window, cx); s });
            self.ports_state = Some(s);
        }
        if self.resizable_state.is_none() {
            self.resizable_state = Some(cx.new(|_| ResizableState::default()));
        }

        let theme = cx.theme();
        let bg = theme.colors.background;
        let border = theme.colors.border;
        let text_primary = theme.colors.foreground;
        let text_secondary = theme.colors.muted_foreground;
        let success_c = theme.colors.success;
        let danger_c = theme.colors.danger;

        let scanning = self.scanning;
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
            // 标题
            .child(div().text_size(px(18.0)).font_weight(FontWeight::BOLD).child("端口扫描"))
            .child(
                v_resizable("scan-split")
                    .with_state(&resizable_state)
                    // ── 输入区 ──
                    .child(
                        resizable_panel()
                            .size(px(100.0))
                            .min_size(px(80.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    // 输入行
                                    .child(
                                        div()
                                            .flex()
                                            .gap(px(8.0))
                                            .items_center()
                                            .child(div().text_size(px(12.0)).text_color(text_secondary).child("主机:"))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .child(Input::new(self.host_state.as_ref().unwrap()).w_full().min_w_0()),
                                            )
                                            .child(div().text_size(px(12.0)).text_color(text_secondary).child("端口:"))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .child(Input::new(self.ports_state.as_ref().unwrap()).w_full().min_w_0()),
                                            ),
                                    )
                                    // 按钮行
                                    .child(
                                        div()
                                            .flex()
                                            .gap(px(8.0))
                                            .child(
                                                if scanning {
                                                    Button::new("btn-scanning").secondary().label("扫描中...")
                                                } else {
                                                    Button::new("btn-scan").primary().label("扫描")
                                                        .on_click(cx.listener(move |this: &mut NetPortScanView, _: &ClickEvent, window: &mut Window, cx: &mut Context<NetPortScanView>| {
                                                            this.start_scan(window, cx);
                                                            cx.notify();
                                                        }))
                                                },
                                            )
                                            .child(
                                                Button::new("btn-clear").ghost().label("清空")
                                                    .on_click(cx.listener(move |this: &mut NetPortScanView, _: &ClickEvent, window: &mut Window, cx: &mut Context<NetPortScanView>| {
                                                        this.clear(window, cx);
                                                        cx.notify();
                                                    })),
                                            ),
                                    ),
                            ),
                    )
                    // ── 结果区 ──
                    .child(
                        resizable_panel()
                            .min_size(px(100.0))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("扫描结果"))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_h_0()
                                            .bg(bg)
                                            .rounded(px(6.0))
                                            .border_1()
                                            .border_color(border)
                                            .p(px(10.0))
                                            .overflow_y_scrollbar()
                                            .children(self.results.iter().map(|info| {
                                                let (color, label) = if info.is_open { (success_c, "开放") } else { (danger_c, "关闭") };
                                                div()
                                                    .flex()
                                                    .gap(px(8.0))
                                                    .text_size(px(13.0))
                                                    .font_family("Consolas, monospace")
                                                    .child(div().text_color(color).child(format!("{:5}", info.port)))
                                                    .child(div().text_color(color).child(label))
                                                    .child(div().text_color(text_secondary).child(info.service.clone().unwrap_or_default()))
                                            })),
                                    )
                                    // 状态
                                    .child(div().text_size(px(12.0)).text_color(text_secondary).child(status)),
                            ),
                    ),
            )
    }
}
