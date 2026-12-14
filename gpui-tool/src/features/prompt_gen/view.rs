//! 提示词生成器 — UI 视图（左侧模板列表 + 右侧编辑区）

use gpui_kit::{
    div, prelude::*, px, ClickEvent, Context, Entity, FontWeight, Render, Window,
    component::{
        button::{Button, ButtonVariants},
        resizable::{h_resizable, resizable_panel, ResizableState},
    },
};
use gpui_kit::component::ActiveTheme;
use gpui_component::input::{Input, Textarea};
use gpui_component::scroll::ScrollableElement;
use gpui_base::input::{InputState, TextareaState};

use super::model::PromptTemplate;
use super::model::PromptStore;
use super::model::UserSection;
use super::storage;

pub struct PromptGenView {
    templates: Vec<PromptTemplate>,
    selected_index: usize,
    resizable_state: Option<Entity<ResizableState>>,
    title_state: Option<gpui_kit::Entity<InputState>>,
    sections_state: Option<gpui_kit::Entity<TextareaState>>,
    fixed_state: Option<gpui_kit::Entity<TextareaState>>,
    generated: String,
    status: String,
}

impl PromptGenView {
    pub fn new() -> Self {
        let store = storage::load().unwrap_or_default();
        Self {
            templates: store.prompts,
            selected_index: 0,
            resizable_state: None,
            title_state: None,
            sections_state: None,
            fixed_state: None,
            generated: String::new(),
            status: "就绪".into(),
        }
    }

    fn current_template(&self) -> Option<&PromptTemplate> {
        self.templates.get(self.selected_index)
    }

    fn get_title(&self, cx: &mut Context<Self>) -> String {
        self.title_state.as_ref().map(|s| s.read(cx).text().to_string()).unwrap_or_default()
    }

    fn get_sections(&self, cx: &mut Context<Self>) -> String {
        self.sections_state.as_ref().map(|s| s.read(cx).text().to_string()).unwrap_or_default()
    }

    fn get_fixed(&self, cx: &mut Context<Self>) -> String {
        self.fixed_state.as_ref().map(|s| s.read(cx).text().to_string()).unwrap_or_default()
    }

    fn load_template(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(t) = self.current_template() {
            if let Some(ref s) = self.title_state {
                s.update(cx, |s, cx| s.set_value(&t.title, window, cx));
            }
            let sections_text = t.user_sections.iter()
                .map(|sec| format!("## {}\n{}", sec.var_name, sec.content))
                .collect::<Vec<_>>()
                .join("\n\n");
            if let Some(ref s) = self.sections_state {
                s.update(cx, |s, cx| s.set_value(&sections_text, window, cx));
            }
            if let Some(ref s) = self.fixed_state {
                s.update(cx, |s, cx| s.set_value(&t.fixed_template, window, cx));
            }
        }
    }

    fn copy_result(&self, _window: &mut Window, cx: &mut Context<Self>) {
        let title = self.get_title(cx);
        let sections = self.get_sections(cx);
        let fixed = self.get_fixed(cx);
        let mut parts: Vec<String> = Vec::new();
        if !title.is_empty() { parts.push(format!("# {}\n", title)); }
        if !fixed.is_empty() {
            parts.push(fixed.replace("${input}", &sections));
        }
        let text = parts.join("\n");
        cx.write_to_clipboard(text.into());
    }

    fn save_template(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        // 先提取所有值，避免借用冲突
        let title = self.get_title(cx);
        let fixed = self.get_fixed(cx);
        let sections_text = self.get_sections(cx);
        let idx = self.selected_index;

        if let Some(t) = self.templates.get_mut(idx) {
            t.title = title;
            t.fixed_template = fixed;
            t.user_sections = parse_sections(&sections_text);
            t.touch();
            let store = PromptStore { prompts: self.templates.clone() };
            if storage::save(&store).is_ok() {
                self.status = "已保存".into();
            } else {
                self.status = "保存失败".into();
            }
            cx.notify();
        }
    }
}

impl Render for PromptGenView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 懒初始化
        if self.resizable_state.is_none() {
            self.resizable_state = Some(cx.new(|_| ResizableState::default()));
        }
        if self.title_state.is_none() {
            let s = cx.new(|cx| { let mut s = InputState::new(window, cx); s.set_value("", window, cx); s });
            self.title_state = Some(s);
        }
        if self.sections_state.is_none() {
            let s = cx.new(|cx| { let mut s = TextareaState::new(window, cx).auto_grow(3, 12); s.set_value("", window, cx); s });
            self.sections_state = Some(s);
        }
        if self.fixed_state.is_none() {
            let s = cx.new(|cx| { let mut s = TextareaState::new(window, cx).auto_grow(2, 8); s.set_value("", window, cx); s });
            self.fixed_state = Some(s);
        }

        let theme = cx.theme();
        let bg = theme.colors.background;
        let surface = theme.colors.sidebar;
        let border = theme.colors.border;
        let text_primary = theme.colors.foreground;
        let text_secondary = theme.colors.muted_foreground;
        let _accent = theme.colors.primary;

        let generated = {
            let title = self.get_title(cx);
            let sections = self.get_sections(cx);
            let fixed = self.get_fixed(cx);
            let mut parts: Vec<String> = Vec::new();
            if !title.is_empty() { parts.push(format!("# {}\n", title)); }
            if !fixed.is_empty() {
                parts.push(fixed.replace("${input}", &sections));
            }
            parts.join("\n")
        };
        let has_content = !generated.is_empty();
        self.generated = generated.clone();
        self.status = if has_content { format!("已生成 ({} 字符)", generated.len()) } else { "就绪".into() };
        let selected = self.selected_index;

        let resizable_state = self.resizable_state.clone().unwrap();

        div()
            .size_full()
            .flex()
            .bg(bg)
            .text_color(text_primary)
            .font_family("Segoe UI, Microsoft YaHei, sans-serif")
            .child(
                h_resizable("prompt-split")
                    .with_state(&resizable_state)
                    // ── 左侧模板列表 ──
                    .child(
                        resizable_panel()
                            .size(px(180.0))
                            .min_size(px(140.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .h_full()
                                    .bg(surface)
                                    .border_r_1()
                                    .border_color(border)
                                    .p(px(12.0))
                                    .gap(px(8.0))
                                    .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("模板列表"))
                                    .child(
                                        div()
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .overflow_y_scrollbar()
                                            .children(self.templates.iter().enumerate().map(|(i, t)| {
                                                let is_sel = i == selected;
                                                if is_sel {
                                                    Button::new(format!("tpl-{}", i)).primary().compact().label(t.title.clone())
                                                } else {
                                                    Button::new(format!("tpl-{}", i)).ghost().compact().label(t.title.clone())
                                                        .on_click(cx.listener(move |this: &mut PromptGenView, _: &ClickEvent, window: &mut Window, cx: &mut Context<PromptGenView>| {
                                                            this.selected_index = i;
                                                            this.load_template(window, cx);
                                                            cx.notify();
                                                        }))
                                                }
                                            })),
                                    ),
                            ),
                    )
                    // ── 右侧编辑区 ──
                    .child(
                        resizable_panel()
                            .min_size(px(320.0))
                            .child(
                                div()
                                    .flex_1()
                                    .h_full()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .p(px(16.0))
                                            .gap(px(12.0))
                                            .overflow_y_scrollbar()
                                            .overflow_hidden()
                                            // 标题
                                            .child(div().text_size(px(18.0)).font_weight(FontWeight::BOLD).child("提示词生成器"))
                                            // 标题输入
                                            .child(
                                                div()
                                                    .w_full()
                                                    .min_w(px(0.0))
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(4.0))
                                                    .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("标题"))
                                                    .child(Input::new(self.title_state.as_ref().unwrap()).w_full().min_w_0()),
                                            )
                                            // 章节输入
                                            .child(
                                                div()
                                                    .w_full()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(4.0))
                                                    .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("章节内容"))
                                                    .child(Textarea::new(self.sections_state.as_ref().unwrap()).w_full().min_w_0()),
                                            )
                                            // 固定提示词
                                            .child(
                                                div()
                                                    .w_full()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(4.0))
                                                    .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("固定提示词"))
                                                    .child(Textarea::new(self.fixed_state.as_ref().unwrap()).w_full().min_w_0()),
                                            )
                                            // 按钮行
                                            .child(
                                                div()
                                                    .flex()
                                                    .gap(px(8.0))
                                                    .child(
                                                        Button::new("btn-copy").secondary().label("复制结果")
                                                            .on_click(cx.listener(move |this: &mut PromptGenView, _: &ClickEvent, window: &mut Window, cx: &mut Context<PromptGenView>| {
                                                                this.copy_result(window, cx);
                                                            })),
                                                    )
                                                    .child(
                                                        Button::new("btn-save").primary().label("保存模板")
                                                            .on_click(cx.listener(move |this: &mut PromptGenView, _: &ClickEvent, window: &mut Window, cx: &mut Context<PromptGenView>| {
                                                                this.save_template(window, cx);
                                                            })),
                                                    ),
                                            )
                                            // 生成结果
                                            .when(!generated.is_empty(), |d| {
                                                d.child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(4.0))
                                                        .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("生成结果"))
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
                                                                .child(generated.clone()),
                                                        ),
                                                )
                                            })
                                            // 状态
                                            .child(div().text_size(px(12.0)).text_color(text_secondary).child(self.status.clone())),
                                    ),
                            ),
                    ),
            )
    }
}

// ── 辅助函数 ────────────────────────────────────

/// 解析 "## var_name\ncontent" 格式的章节文本回 UserSection 列表
fn parse_sections(text: &str) -> Vec<UserSection> {
    let mut sections = Vec::new();
    let mut current_name = String::new();
    let mut current_content = String::new();

    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            if !current_name.is_empty() {
                sections.push(UserSection {
                    var_name: std::mem::take(&mut current_name),
                    content: std::mem::take(&mut current_content),
                });
            }
            current_name = name.trim().to_string();
        } else if !current_name.is_empty() {
            if !current_content.is_empty() { current_content.push('\n'); }
            current_content.push_str(line);
        }
    }
    if !current_name.is_empty() {
        sections.push(UserSection { var_name: current_name, content: current_content });
    }
    sections
}
