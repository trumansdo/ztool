//! UI 组件库展示 — gpui-kit 完整交互式组件示例 (基于测试文件确认的 API)

use gpui_kit::{div, prelude::*, px, ClickEvent, Context, Entity, FontWeight, Keystroke, Render, Window};
use gpui_component::{
    button::{Button, ButtonVariants, DropdownButton},
    label::Label,
    badge::Badge,
    avatar::Avatar,
    checkbox::Checkbox,
    switch::Switch,
    radio::{Radio},
    input::{Input, InputState, Textarea, TextareaState},
    slider::{Slider, SliderState},
    progress::{Progress, ProgressCircle},
    spinner::Spinner,
    skeleton::Skeleton,
    separator::Separator,
    collapsible::Collapsible,
    accordion::Accordion,
    breadcrumb::{Breadcrumb, BreadcrumbItem},
    tab::{Tab, TabBar},
    table::{DataTable, TableDelegate, TableState, Column},
    tree::{Tree, TreeItem, TreeState},
    alert::Alert,
    kbd::Kbd,
    link::Link,
    tag::Tag,
    status_bar::StatusBar,
    stepper::{Stepper, StepperItem},
    popover::Popover,
    clipboard::Clipboard,
    date_picker::{DatePicker, DatePickerState},
    select::{SearchableVec, Select, SelectState},
    Icon, IconName,
    ActiveTheme,
    scroll::ScrollableElement,
    IndexPath,
    list::ListItem,
};

pub struct UiLibsView {
    click_count: u32,
    input_state: Entity<InputState>,
    textarea_state: Entity<TextareaState>,
    slider_state: Entity<SliderState>,
    tree_state: Entity<TreeState>,
    table_state: Entity<TableState<DemoTableDelegate>>,
    date_state: Entity<DatePickerState>,
    select_state: Entity<SelectState<SearchableVec<&'static str>>>,
    checked_a: bool,
    checked_b: bool,
    switch_on: bool,
    radio_val: u8,
    active_tab: usize,
    stepper_step: usize,
    accordion_open: Vec<usize>,
    collapsible_open: bool,
}

struct DemoTableDelegate;
impl TableDelegate for DemoTableDelegate {
    fn columns_count(&self, _: &gpui_kit::App) -> usize { 3 }
    fn rows_count(&self, _: &gpui_kit::App) -> usize { 3 }
    fn column(&self, ix: usize, _: &gpui_kit::App) -> Column {
        Column::new(format!("col-{ix}"), ["姓名", "年龄", "城市"][ix]).width(px(120.))
    }
    fn render_td(&mut self, row: usize, col: usize, _: &mut Window, _: &mut Context<TableState<Self>>) -> impl IntoElement {
        let data = [["张三", "28", "北京"], ["李四", "32", "上海"], ["王五", "25", "深圳"]];
        div().child(data[row][col])
    }
}

impl UiLibsView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input_state = cx.new(|cx| InputState::new(window, cx));
        let textarea_state = cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 10));
        let slider_state = cx.new(|_| SliderState::new().default_value(50.).step(1.));
        let tree_state = cx.new(|cx| {
            TreeState::new(cx).items(vec![
                TreeItem::new("root", "根节点").child(TreeItem::new("c1", "子节点 1").child(TreeItem::new("g1", "孙节点 1.1"))).child(TreeItem::new("c2", "子节点 2")),
            ])
        });
        let table_state = cx.new(|cx| TableState::new(DemoTableDelegate, window, cx));
        let date_state = cx.new(|cx| DatePickerState::new(window, cx));
        let select_state = cx.new(|cx| SelectState::new(SearchableVec::new(vec!["Rust", "Go", "TypeScript"]), Some(IndexPath::new(0)), window, cx));
        Self {
            click_count: 0, input_state, textarea_state, slider_state, tree_state, table_state, date_state, select_state,
            checked_a: true, checked_b: false, switch_on: false, radio_val: 1, active_tab: 0, stepper_step: 0,
            accordion_open: vec![], collapsible_open: false,
        }
    }
}

impl Render for UiLibsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let bg = theme.colors.background; let border = theme.colors.border;
        let t1 = theme.colors.foreground; let t2 = theme.colors.muted_foreground; let accent = theme.colors.primary;

        div().size_full().flex().flex_col().bg(bg).text_color(t1).font_family("Segoe UI, Microsoft YaHei, sans-serif").p(px(24.0)).gap(px(20.0)).overflow_y_scrollbar()
            .child(div().text_size(px(18.0)).font_weight(FontWeight::BOLD).child("UI 组件库展示"))
            .child(div().text_size(px(13.0)).text_color(t2).child("gpui-kit 内置组件交互式示例 — 基于测试文件确认的 API"))
            .child(div().w_full().h(px(1.0)).bg(border))

            // ═══ 基础组件 ═══
            .child(cat("基础组件"))
            .child(sec("按钮 Button (5 变体)")).child(self.buttons(cx))
            .child(sec("图标 Icon (8 个)")).child(self.icons())
            .child(sec("标签 Label (3 样式)")).child(self.labels())
            .child(sec("徽标 Badge (4) / 标签 Tag (2)")).child(self.badges())
            .child(sec("头像 Avatar (3)")).child(self.avatars())
            .child(sec("键盘快捷键 Kbd / 链接 Link")).child(self.kbd_link())
            .child(div().w_full().h(px(1.0)).bg(border))

            // ═══ 表单组件 ═══
            .child(cat("表单组件"))
            .child(sec("输入框 Input / 文本域 Textarea")).child(self.inputs())
            .child(sec("复选框 Checkbox (2) / 开关 Switch")).child(self.checks(cx))
            .child(sec("单选 Radio (3)")).child(self.radios(cx))
            .child(sec("滑块 Slider")).child(self.sliders())
            .child(sec("下拉选择 Select")).child(self.selects())
            .child(div().w_full().h(px(1.0)).bg(border))

            // ═══ 导航组件 ═══
            .child(cat("导航组件"))
            .child(sec("标签页 TabBar (3)")).child(self.tabs(cx))
            .child(sec("步骤条 Stepper (2)")).child(self.steppers(cx))
            .child(sec("面包屑 Breadcrumb (3)")).child(self.breadcrumbs())
            .child(div().w_full().h(px(1.0)).bg(border))

            // ═══ 数据展示 ═══
            .child(cat("数据展示"))
            .child(sec("数据表格 DataTable (3×3)")).child(self.tables())
            .child(sec("树 Tree (3 层)")).child(self.trees())
            .child(sec("手风琴 Accordion (2 项)")).child(self.accordions(cx))
            .child(div().w_full().h(px(1.0)).bg(border))

            // ═══ 反馈组件 ═══
            .child(cat("反馈组件"))
            .child(sec("进度条 Progress (2) / 圆形进度 ProgressCircle / 加载 Spinner (3) / 骨架屏 Skeleton (2)")).child(self.progresses())
            .child(sec("警告 Alert (2) / 剪贴板 Clipboard")).child(self.alerts_clipboard())
            .child(div().w_full().h(px(1.0)).bg(border))

            // ═══ 复杂组件 ═══
            .child(cat("复杂组件"))
            .child(sec("弹出框 Popover / 日期选择 DatePicker / 下拉按钮 DropdownButton")).child(self.complex())
            .child(div().w_full().h(px(1.0)).bg(border))

            // ═══ 布局组件 ═══
            .child(cat("布局组件"))
            .child(sec("分隔线 Separator (横/竖) / 折叠面板 Collapsible / 状态栏 StatusBar")).child(self.layouts(cx))
            .child(div().w_full().h(px(1.0)).bg(border))

            // ═══ 主题色板 ═══
            .child(cat("主题色板"))
            .child(div().flex().flex_wrap().gap(px(8.0))
                .child(swatch("Primary", accent)).child(swatch("Background", bg)).child(swatch("Border", border))
                .child(swatch("Text", t1)).child(swatch("Muted", t2))
                .child(swatch("Success", theme.colors.success)).child(swatch("Warning", theme.colors.warning)).child(swatch("Danger", theme.colors.danger)))
    }
}

// ── 交互式组件渲染 ──────────────────────────────────

impl UiLibsView {
    fn buttons(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(8.0)).items_center()
            .child(Button::new("btn-pri").primary().label("Primary").on_click(cx.listener(|t: &mut Self, _: &ClickEvent, _w: &mut Window, cx: &mut Context<Self>| { t.click_count += 1; cx.notify(); })))
            .child(Button::new("btn-sec").secondary().label("Secondary").on_click(cx.listener(|t: &mut Self, _: &ClickEvent, _w: &mut Window, cx: &mut Context<Self>| { t.click_count += 1; cx.notify(); })))
            .child(Button::new("btn-gh").ghost().label("Ghost").on_click(cx.listener(|t: &mut Self, _: &ClickEvent, _w: &mut Window, cx: &mut Context<Self>| { t.click_count += 1; cx.notify(); })))
            .child(Button::new("btn-dg").danger().label("Danger").on_click(cx.listener(|t: &mut Self, _: &ClickEvent, _w: &mut Window, cx: &mut Context<Self>| { t.click_count += 1; cx.notify(); })))
            .child(Button::new("btn-ico").ghost().icon(IconName::Bot))
            .child(div().text_size(px(12.0)).text_color(cx.theme().colors.muted_foreground).child(format!("点击: {}", self.click_count)))
    }

    fn icons(&self) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(12.0))
            .child(idemo(IconName::Bot, "Bot")).child(idemo(IconName::Cpu, "Cpu")).child(idemo(IconName::Settings, "Settings")).child(idemo(IconName::Info, "Info"))
            .child(idemo(IconName::Globe, "Globe")).child(idemo(IconName::Search, "Search")).child(idemo(IconName::Check, "Check")).child(idemo(IconName::Close, "Close"))
    }

    fn labels(&self) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(12.0)).items_center()
            .child(Label::new("默认标签")).child(Label::new("大号").text_size(px(18.0))).child(Label::new("加粗").font_weight(FontWeight::BOLD))
    }

    fn badges(&self) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(8.0)).items_center()
            .child(Badge::new().child("默认")).child(Badge::new().child("成功")).child(Badge::new().child("警告")).child(Badge::new().child("危险"))
            .child(Tag::new().child("标签1")).child(Tag::new().child("标签2"))
    }

    fn avatars(&self) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(8.0)).items_center()
            .child(Avatar::new().name("张三")).child(Avatar::new().name("李四")).child(Avatar::new().name("王五"))
    }

    fn kbd_link(&self) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(12.0)).items_center()
            .child(Kbd::new(Keystroke::parse("ctrl+k").unwrap())).child(Link::new("link1").child("链接示例"))
    }

    fn inputs(&self) -> impl IntoElement {
        div().flex().flex_col().gap(px(8.0))
            .child(Input::new(&self.input_state).w(px(280.0))).child(Textarea::new(&self.textarea_state).w(px(400.0)))
    }

    fn checks(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(16.0)).items_center()
            .child(Checkbox::new("chk-a").checked(self.checked_a).label("已选").on_change(cx.listener(|t: &mut Self, v: &bool, _w: &mut Window, cx: &mut Context<Self>| { t.checked_a = *v; cx.notify(); })))
            .child(Checkbox::new("chk-b").checked(self.checked_b).label("未选").on_change(cx.listener(|t: &mut Self, v: &bool, _w: &mut Window, cx: &mut Context<Self>| { t.checked_b = *v; cx.notify(); })))
            .child(Switch::new("sw1").checked(self.switch_on).label(if self.switch_on { "开" } else { "关" }).on_change(cx.listener(|t: &mut Self, v: &bool, _w: &mut Window, cx: &mut Context<Self>| { t.switch_on = *v; cx.notify(); })))
    }

    fn radios(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(16.0)).items_center()
            .child(Radio::new("r1").checked(self.radio_val == 1).label("选项 A").on_click(cx.listener(|t: &mut Self, _v: &bool, _w: &mut Window, cx: &mut Context<Self>| { t.radio_val = 1; cx.notify(); })))
            .child(Radio::new("r2").checked(self.radio_val == 2).label("选项 B").on_click(cx.listener(|t: &mut Self, _v: &bool, _w: &mut Window, cx: &mut Context<Self>| { t.radio_val = 2; cx.notify(); })))
            .child(Radio::new("r3").checked(self.radio_val == 3).label("选项 C").on_click(cx.listener(|t: &mut Self, _v: &bool, _w: &mut Window, cx: &mut Context<Self>| { t.radio_val = 3; cx.notify(); })))
    }

    fn sliders(&self) -> impl IntoElement {
        div().flex().gap(px(12.0)).items_center().child(Slider::new(&self.slider_state).w(px(200.0)))
    }

    fn selects(&self) -> impl IntoElement {
        Select::new(&self.select_state).id("lang-select").title_prefix("语言: ").w(px(200.0))
    }

    fn tabs(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let labels = vec!["概览", "详情", "设置"];
        TabBar::new("tbar").selected_index(self.active_tab).children(labels.iter().map(|l| Tab::new().label(*l))).on_click(cx.listener(|t: &mut Self, i: &usize, _w: &mut Window, cx: &mut Context<Self>| { t.active_tab = *i; cx.notify(); }))
    }

    fn steppers(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        Stepper::new("wiz").selected_index(self.stepper_step).items([StepperItem::new().child("步骤 1"), StepperItem::new().child("步骤 2")]).on_click(cx.listener(|t: &mut Self, s: &usize, _w: &mut Window, cx: &mut Context<Self>| { t.stepper_step = *s; cx.notify(); }))
    }

    fn breadcrumbs(&self) -> impl IntoElement {
        Breadcrumb::new().child(BreadcrumbItem::new("首页")).child(BreadcrumbItem::new("分类")).child(BreadcrumbItem::new("详情"))
    }

    fn tables(&self) -> impl IntoElement {
        DataTable::new(&self.table_state)
    }

    fn trees(&self) -> impl IntoElement {
        Tree::new(&self.tree_state, |ix, entry, _, _, _| ListItem::new(("file", ix)).child(entry.item().label.clone())).h(px(160.0))
    }

    fn accordions(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        Accordion::new("acc").h_auto().item(|item| item.title("第一节 什么是 gpui-kit？").open(self.accordion_open.contains(&0)).child(div().p(px(8.0)).child("gpui-kit 是基于 GPUI 的组件库，提供 70+ 开箱即用的 UI 组件。")))
            .item(|item| item.title("第二节 安装与使用").open(self.accordion_open.contains(&1)).child(div().p(px(8.0)).child("在 Cargo.toml 中添加 gpui-kit = \"0.9\" 即可开始使用。")))
            .on_toggle_click(cx.listener(|t: &mut Self, open: &[usize], _w: &mut Window, cx: &mut Context<Self>| { t.accordion_open = open.to_vec(); cx.notify(); }))
    }

    fn progresses(&self) -> impl IntoElement {
        div().flex().flex_col().gap(px(8.0)).w(px(300.0))
            .child(Progress::new("pg1").value(0.75)).child(Progress::new("pg2").value(0.45))
            .child(ProgressCircle::new("pc1").value(0.65))
            .child(div().flex().gap(px(12.0)).items_center().child(Spinner::new()).child(Spinner::new()).child(Spinner::new()))
            .child(Skeleton::new()).child(Skeleton::new())
    }

    fn alerts_clipboard(&self) -> impl IntoElement {
        div().flex().flex_col().gap(px(8.0))
            .child(Alert::new("al1", "这是一条警告信息")).child(Alert::new("al2", "这是一条成功信息"))
            .child(Clipboard::new("cb1").value("sk-1234-abcd").tooltip("复制"))
    }

    fn complex(&self) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(12.0)).items_center()
            .child(Popover::new("pop1").trigger(Button::new("pop-btn").ghost().label("弹出")).content(|_, _, _| div().w(px(200.0)).h(px(80.0)).p(px(12.0)).child("弹出内容")))
            .child(DatePicker::new(&self.date_state).cleanable(true))
            .child(DropdownButton::new("ddb").button(Button::new("ddb-btn").label("更多")).dropdown_menu(|menu, _, _| menu))
    }

    fn layouts(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().gap(px(8.0))
            .child(div().flex().gap(px(12.0)).items_center().child(Separator::horizontal().w(px(100.0))).child(Separator::vertical().h(px(24.0))))
            .child(Collapsible::new().open(self.collapsible_open)
                .child(Button::new("col-btn").ghost().label(if self.collapsible_open { "收起" } else { "展开" }).on_click(cx.listener(|t: &mut Self, _: &ClickEvent, _w: &mut Window, cx: &mut Context<Self>| { t.collapsible_open = !t.collapsible_open; cx.notify(); })))
                .child(div().p(px(8.0)).child("可折叠内容区域")))
            .child(StatusBar::new().left("就绪").right("行 1, 列 1"))
    }
}

// ── 辅助函数 ────────────────────────────────────────

fn cat(title: &str) -> impl IntoElement { div().text_size(px(15.0)).font_weight(FontWeight::BOLD).mt(px(8.0)).child(title.to_string()) }
fn sec(title: &str) -> impl IntoElement { div().text_size(px(13.0)).font_weight(FontWeight::SEMIBOLD).text_color(gpui_kit::Hsla { h: 0.0, s: 0.0, l: 0.4, a: 1.0 }).child(title.to_string()) }
fn idemo(icon: IconName, label: &str) -> impl IntoElement { div().flex().flex_col().items_center().gap(px(4.0)).child(Icon::new(icon).size(px(20.0))).child(div().text_size(px(10.0)).child(label.to_string())) }
fn swatch(label: &str, color: gpui_kit::Hsla) -> impl IntoElement { div().flex().flex_col().items_center().gap(px(4.0)).child(div().size(px(40.0)).rounded(px(6.0)).bg(color).border_1().border_color(gpui_kit::Hsla { a: 0.2, ..color })).child(div().text_size(px(11.0)).child(label.to_string())) }
