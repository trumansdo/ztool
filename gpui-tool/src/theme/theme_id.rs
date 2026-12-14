//! 主题标识类型
//!
//! `ThemeId` 是主题的唯一标识符，可序列化，用于菜单选择与持久化。
//! 与 gui_tool 版本相比，移除了 iced::Theme 映射，仅保留纯数据。

use serde::{Deserialize, Serialize};

/// 主题标识符
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ThemeId {
    pub name: String,
    pub dark: bool,
}

impl ThemeId {
    pub fn new(name: impl Into<String>, dark: bool) -> Self {
        Self { name: name.into(), dark }
    }

    pub fn dark() -> Self { Self::new("Dark", true) }
    pub fn light() -> Self { Self::new("Light", false) }

    /// 所有可用主题
    pub fn all() -> &'static [ThemeId] {
        Box::leak(Box::new(vec![
            Self::light(),
            Self::dark(),
            Self::new("Dracula", true),
            Self::new("Nord", true),
            Self::new("Solarized Light", false),
            Self::new("Solarized Dark", true),
            Self::new("Gruvbox Light", false),
            Self::new("Gruvbox Dark", true),
            Self::new("Catppuccin Latte", false),
            Self::new("Catppuccin Frappé", true),
            Self::new("Catppuccin Macchiato", true),
            Self::new("Catppuccin Mocha", true),
            Self::new("Tokyo Night", true),
            Self::new("Tokyo Night Storm", true),
            Self::new("Tokyo Night Light", false),
            Self::new("Kanagawa Wave", true),
            Self::new("Kanagawa Dragon", true),
            Self::new("Kanagawa Lotus", false),
            Self::new("Moonfly", true),
            Self::new("Nightfly", true),
            Self::new("Oxocarbon", true),
            Self::new("Ferra", true),
        ]))
    }
}

impl std::fmt::Display for ThemeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}
