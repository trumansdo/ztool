//! ZTool 应用根组件 — gpui-kit 经典管理界面布局
//!
//! 布局：左侧 Sidebar 导航 + 右侧内容区

use gpui_kit::{
    AnyElement, div, prelude::*, px, App, ClickEvent, Context, CursorStyle, Entity, FontWeight,
    MouseButton, Pixels, Render, ResizeEdge, WeakEntity, Window,
    component::{
        Icon, IconName, TitleBar,
        resizable::{h_resizable, resizable_panel, ResizableState},
        sidebar::{Sidebar, SidebarHeader, SidebarMenu, SidebarMenuItem},
    },
};
use gpui_kit::component::ActiveTheme;

use crate::features::{
    prompt_gen::PromptGenView,
    json_fmt::JsonFmtView,
    net_port_scan::NetPortScanView,
    net_capture::NetCaptureView,
    ui_libs::UiLibsView,
    pyramid_3d::Pyramid3dView,
    music_wave::MusicWaveView,
};

// ── Tab 定义 ──────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    PromptGen,
    JsonFmt,
    NetPortScan,
    NetCapture,
    UiLibs,
    Pyramid3d,
    MusicWave,
    Settings,
    About,
}

impl Tab {
    pub fn all() -> &'static [Tab] {
        &[
            Tab::PromptGen, Tab::JsonFmt, Tab::NetPortScan, Tab::NetCapture,
            Tab::UiLibs, Tab::Pyramid3d, Tab::MusicWave,
            Tab::Settings, Tab::About,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Tab::PromptGen => "提示词生成",
            Tab::JsonFmt => "JSON 格式化",
            Tab::NetPortScan => "端口扫描",
            Tab::NetCapture => "网络抓包",
            Tab::UiLibs => "UI 组件库",
            Tab::Pyramid3d => "3D 金字塔",
            Tab::MusicWave => "音乐波形",
            Tab::Settings => "设置",
            Tab::About => "关于",
        }
    }

    pub fn icon(&self) -> IconName {
        match self {
            Tab::PromptGen => IconName::Bot,
            Tab::JsonFmt => IconName::File,
            Tab::NetPortScan => IconName::Search,
            Tab::NetCapture => IconName::Globe,
            Tab::UiLibs => IconName::Cpu,
            Tab::Pyramid3d => IconName::Cpu,
            Tab::MusicWave => IconName::Cpu,
            Tab::Settings => IconName::Settings,
            Tab::About => IconName::Info,
        }
    }
}

// ── AppRoot ───────────────────────────────────────────────

pub struct AppRoot {
    selected_tab: Tab,
    resizable_state: Entity<ResizableState>,
    prompt_gen: Option<Entity<PromptGenView>>,
    json_fmt: Option<Entity<JsonFmtView>>,
    net_port_scan: Option<Entity<NetPortScanView>>,
    net_capture: Option<Entity<NetCaptureView>>,
    ui_libs: Option<Entity<UiLibsView>>,
    pyramid_3d: Option<Entity<Pyramid3dView>>,
    music_wave: Option<Entity<MusicWaveView>>,
}

impl AppRoot {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            selected_tab: Tab::PromptGen,
            resizable_state: cx.new(|_| ResizableState::default()),
            prompt_gen: None,
            json_fmt: None,
            net_port_scan: None,
            net_capture: None,
            ui_libs: None,
            pyramid_3d: None,
            music_wave: None,
        }
    }

    fn render_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let muted_fg = theme.colors.muted_foreground;

        match self.selected_tab {
            Tab::PromptGen => {
                if self.prompt_gen.is_none() { self.prompt_gen = Some(cx.new(|_cx| PromptGenView::new())); }
                div().size_full().overflow_hidden().child(self.prompt_gen.clone().unwrap())
            },
            Tab::JsonFmt => {
                if self.json_fmt.is_none() { self.json_fmt = Some(cx.new(|_cx| JsonFmtView::new())); }
                div().size_full().overflow_hidden().child(self.json_fmt.clone().unwrap())
            },
            Tab::NetPortScan => {
                if self.net_port_scan.is_none() { self.net_port_scan = Some(cx.new(|_cx| NetPortScanView::new())); }
                div().size_full().overflow_hidden().child(self.net_port_scan.clone().unwrap())
            },
            Tab::NetCapture => {
                if self.net_capture.is_none() { self.net_capture = Some(cx.new(|_cx| NetCaptureView::new())); }
                div().size_full().overflow_hidden().child(self.net_capture.clone().unwrap())
            },
            Tab::UiLibs => {
                if self.ui_libs.is_none() { self.ui_libs = Some(cx.new(|cx| UiLibsView::new(window, cx))); }
                div().size_full().overflow_hidden().child(self.ui_libs.clone().unwrap())
            },
            Tab::Pyramid3d => {
                if self.pyramid_3d.is_none() { self.pyramid_3d = Some(cx.new(|_cx| Pyramid3dView::new())); }
                div().size_full().overflow_hidden().child(self.pyramid_3d.clone().unwrap())
            },
            Tab::MusicWave => {
                if self.music_wave.is_none() { self.music_wave = Some(cx.new(|cx| MusicWaveView::new(window, cx))); }
                div().size_full().overflow_hidden().child(self.music_wave.clone().unwrap())
            },
            Tab::Settings => div().size_full().overflow_hidden().child(placeholder("设置", "应用配置与偏好", IconName::Settings, theme.colors.primary, muted_fg)),
            Tab::About => div().size_full().overflow_hidden().child(placeholder("关于 ZTool", "v0.1.0 — 基于 gpui-kit 构建", IconName::Info, theme.colors.primary, muted_fg)),
        }
    }
}

fn placeholder(title: &str, desc: &str, icon: IconName, accent: gpui_kit::Hsla, muted: gpui_kit::Hsla) -> impl IntoElement {
    let title = title.to_string();
    let desc = desc.to_string();
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(16.0))
        .child(Icon::new(icon).size(px(48.0)).text_color(accent))
        .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(div().text_sm().text_color(muted).child(desc))
}

impl Render for AppRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected_tab;
        let weak_entity: WeakEntity<AppRoot> = cx.entity().downgrade();
        let theme = cx.theme().clone();
        let resizable_state = self.resizable_state.clone();

        let menu_items = Tab::all().iter().map(move |tab| {
            let we = weak_entity.clone();
            let t = *tab;
            SidebarMenuItem::new(t.label())
                .icon(Icon::new(t.icon()))
                .active(selected == t)
                .on_click(move |_: &ClickEvent, _window: &mut Window, cx: &mut App| {
                    we.update(cx, |this, _cx| { this.selected_tab = t; }).ok();
                })
        });

        // 窗口根容器：relative 为绝对定位热区提供锚点
        div()
            .size_full()
            .relative()
            .bg(theme.colors.background)
            .children(create_resize_handles())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .child(TitleBar::new().child("ZTool"))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(
                                h_resizable("main-split")
                                    .with_state(&resizable_state)
                                    .child(
                                        resizable_panel()
                                            .size(px(200.0))
                                            .min_size(px(160.0))
                                            .child(
                                                Sidebar::new("main-sidebar")
                                                    .size_full()
                                                    .header(
                                                        SidebarHeader::new().child(
                                                            div()
                                                                .flex()
                                                                .items_center()
                                                                .gap(px(8.0))
                                                                .child(
                                                                    div()
                                                                        .flex()
                                                                        .items_center()
                                                                        .justify_center()
                                                                        .size(px(28.0))
                                                                        .rounded(px(8.0))
                                                                        .bg(theme.colors.primary)
                                                                        .text_color(theme.colors.primary_foreground)
                                                                        .font_weight(FontWeight::BOLD)
                                                                        .text_sm()
                                                                        .child("Z"),
                                                                )
                                                                .child(div().font_weight(FontWeight::SEMIBOLD).text_sm().child("ZTool")),
                                                        ),
                                                    )
                                                    .child(SidebarMenu::new().children(menu_items)),
                                            ),
                                    )
                                    .child(
                                        resizable_panel()
                                            .min_size(px(320.0))
                                            .child(
                                                div()
                                                    .size_full()
                                                    .flex()
                                                    .flex_col()
                                                    .overflow_hidden()
                                                    .child(self.render_content(window, cx)),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}

// ── 8 向窗口缩放热区 ────────────────────────────────────

fn create_resize_handles() -> Vec<AnyElement> {
    let hit = px(6.0);
    vec![
        resize_handle(ResizeEdge::Top, hit, 12.0),
        resize_handle(ResizeEdge::Bottom, hit, 12.0),
        resize_handle(ResizeEdge::Left, hit, 12.0),
        resize_handle(ResizeEdge::Right, hit, 12.0),
        resize_handle(ResizeEdge::TopLeft, hit * 1.5, 0.0),
        resize_handle(ResizeEdge::TopRight, hit * 1.5, 0.0),
        resize_handle(ResizeEdge::BottomLeft, hit * 1.5, 0.0),
        resize_handle(ResizeEdge::BottomRight, hit * 1.5, 0.0),
    ]
}

fn resize_handle(edge: ResizeEdge, thickness: Pixels, corner_inset: f32) -> AnyElement {
    let mut el = div().absolute();

    match edge {
        ResizeEdge::Top => {
            el = el.top_0().left(px(corner_inset)).right(px(corner_inset)).h(thickness);
            el = el.cursor(CursorStyle::ResizeUpDown);
        }
        ResizeEdge::Bottom => {
            el = el.bottom_0().left(px(corner_inset)).right(px(corner_inset)).h(thickness);
            el = el.cursor(CursorStyle::ResizeUpDown);
        }
        ResizeEdge::Left => {
            el = el.left_0().top(px(corner_inset)).bottom(px(corner_inset)).w(thickness);
            el = el.cursor(CursorStyle::ResizeLeftRight);
        }
        ResizeEdge::Right => {
            el = el.right_0().top(px(corner_inset)).bottom(px(corner_inset)).w(thickness);
            el = el.cursor(CursorStyle::ResizeLeftRight);
        }
        ResizeEdge::TopLeft => {
            el = el.top_0().left_0().size(thickness);
            el = el.cursor(CursorStyle::ResizeUpLeftDownRight);
        }
        ResizeEdge::TopRight => {
            el = el.top_0().right_0().size(thickness);
            el = el.cursor(CursorStyle::ResizeUpRightDownLeft);
        }
        ResizeEdge::BottomLeft => {
            el = el.bottom_0().left_0().size(thickness);
            el = el.cursor(CursorStyle::ResizeUpRightDownLeft);
        }
        ResizeEdge::BottomRight => {
            el = el.bottom_0().right_0().size(thickness);
            el = el.cursor(CursorStyle::ResizeUpLeftDownRight);
        }
    }

    el.on_mouse_down(MouseButton::Left, move |_, window, _cx| {
        window.start_window_resize(edge);
    })
    .into_any_element()
}
