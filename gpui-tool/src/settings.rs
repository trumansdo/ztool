//! 设置持久化模块
//!
//! 定义应用设置的加载/保存接口，支持文件系统和内存两种后端。

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

// ── ThemeId（简化版，移除 iced 依赖）───────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ThemeId {
    pub name: String,
    pub dark: bool,
}

impl ThemeId {
    pub fn dark() -> Self { Self { name: "Dark".into(), dark: true } }
    pub fn light() -> Self { Self { name: "Light".into(), dark: false } }
}

impl std::fmt::Display for ThemeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

// ── AppSettings ─────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme_id: ThemeId,
    pub window_width: f32,
    pub window_height: f32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { theme_id: ThemeId::dark(), window_width: 1000.0, window_height: 700.0 }
    }
}

// ── SettingsStore trait ─────────────────────────────────

pub trait SettingsStore {
    fn load(&self) -> Result<AppSettings, String>;
    fn save(&self, settings: &AppSettings) -> Result<(), String>;
}

// ── FsSettingsStore ─────────────────────────────────────

pub struct FsSettingsStore {
    path: PathBuf,
}

impl FsSettingsStore {
    pub fn new(path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建设置目录失败: {}", e))?;
        }
        Ok(Self { path })
    }
}

impl SettingsStore for FsSettingsStore {
    fn load(&self) -> Result<AppSettings, String> {
        if !self.path.exists() { return Ok(AppSettings::default()); }
        let content = fs::read_to_string(&self.path).map_err(|e| format!("读取设置文件失败: {}", e))?;
        serde_json::from_str(&content).map_err(|e| format!("解析设置 JSON 失败: {}", e))
    }
    fn save(&self, settings: &AppSettings) -> Result<(), String> {
        let content = serde_json::to_string_pretty(settings).map_err(|e| format!("序列化设置失败: {}", e))?;
        fs::write(&self.path, content).map_err(|e| format!("写入设置文件失败: {}", e))
    }
}

// ── MemSettingsStore ────────────────────────────────────

pub struct MemSettingsStore {
    store: RefCell<Option<AppSettings>>,
}

impl Default for MemSettingsStore {
    fn default() -> Self { Self { store: RefCell::new(None) } }
}

impl MemSettingsStore {
    pub fn new() -> Self { Self::default() }
}

impl SettingsStore for MemSettingsStore {
    fn load(&self) -> Result<AppSettings, String> {
        Ok(self.store.borrow().clone().unwrap_or_else(AppSettings::default))
    }
    fn save(&self, settings: &AppSettings) -> Result<(), String> {
        *self.store.borrow_mut() = Some(settings.clone());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mem_default_on_first_load() {
        let store = MemSettingsStore::new();
        let settings = store.load().unwrap();
        assert_eq!(settings.theme_id, ThemeId::dark());
    }

    #[test]
    fn mem_save_and_load() {
        let store = MemSettingsStore::new();
        let mut settings = store.load().unwrap();
        settings.theme_id = ThemeId::light();
        store.save(&settings).unwrap();
        assert_eq!(store.load().unwrap().theme_id, ThemeId::light());
    }
}
