//! AI 提示词生成器
//!
//! 管理提示词模板的 CRUD，编辑用户输入区和固定模板，实时预览。

pub mod model;
pub mod storage;
pub mod template;
pub mod view;

pub use view::PromptGenView;
