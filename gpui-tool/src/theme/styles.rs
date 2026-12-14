//! 主题样式策略接口（gpui-kit 适配版）
//!
//! 定义主题抽象层的核心契约。
//! 与 gui_tool 版本的区别：
//! - 移除 iced::Theme 相关方法
//! - 使用 gpui-kit 的样式类型
//! - 保留策略模式架构

use std::fmt::Debug;
use crate::theme::tokens::Tokens;

/// 主题样式策略接口
pub trait ThemeStyles: Debug + Send + Sync {
    /// 设计令牌访问
    fn tokens(&self) -> &Tokens;

    /// 是否为暗色主题
    fn is_dark(&self) -> bool;

    /// 主题名称
    fn name(&self) -> &str;
}
