//! 设计令牌类型（gpui-kit 适配版）
//!
//! 使用 gpui-kit 的颜色/间距/字体类型。

use gpui_kit::*;

/// 字体层级描述
#[derive(Debug, Clone, PartialEq)]
pub struct FontLevel {
    pub family: String,
    pub size: f32,
    pub weight: f32, // 400=Normal, 700=Bold
}

impl FontLevel {
    pub const fn new(family: String, size: f32, weight: f32) -> Self {
        Self { family, size, weight }
    }
}

/// 设计令牌集合
#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    // 颜色
    pub background: Hsla,
    pub surface: Hsla,
    pub surface_raised: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub accent: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub border: Hsla,

    // 间距
    pub spacing_xs: f32,
    pub spacing_sm: f32,
    pub spacing_md: f32,
    pub spacing_lg: f32,
    pub spacing_xl: f32,

    // 圆角
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    pub radius_full: f32,

    // 字体
    pub font_body: FontLevel,
    pub font_title: FontLevel,
    pub font_caption: FontLevel,
    pub font_mono: FontLevel,

    // 边框
    pub border_width: f32,
}

impl Default for Tokens {
    fn default() -> Self {
        Self {
            background: hsla(0.0, 0.0, 0.04, 1.0),
            surface: hsla(0.0, 0.0, 0.09, 1.0),
            surface_raised: hsla(0.0, 0.0, 0.15, 1.0),
            text_primary: hsla(0.0, 0.0, 0.98, 1.0),
            text_secondary: hsla(0.0, 0.0, 0.64, 1.0),
            accent: hsla(0.0, 0.0, 0.98, 1.0),
            success: hsla(134.0, 0.61, 0.58, 1.0),
            warning: hsla(45.0, 0.93, 0.56, 1.0),
            danger: hsla(0.0, 0.68, 0.50, 1.0),
            border: hsla(0.0, 0.0, 0.15, 1.0),

            spacing_xs: 4.0,
            spacing_sm: 8.0,
            spacing_md: 12.0,
            spacing_lg: 16.0,
            spacing_xl: 24.0,

            radius_sm: 3.0,
            radius_md: 6.0,
            radius_lg: 8.0,
            radius_full: 9999.0,

            font_body: FontLevel::new("Segoe UI".into(), 14.0, 400.0),
            font_title: FontLevel::new("Segoe UI".into(), 20.0, 700.0),
            font_caption: FontLevel::new("Segoe UI".into(), 12.0, 400.0),
            font_mono: FontLevel::new("Cascadia Code".into(), 13.0, 400.0),

            border_width: 1.0,
        }
    }
}
