//! 文档服务抽象
//!
//! 定义文档级 CRUD 接口，支持文件系统和内存两种后端。

use serde::{de::DeserializeOwned, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

pub trait DocumentService<D> {
    fn list(&self) -> Result<Vec<String>, String>;
    fn read(&self, id: &str) -> Result<D, String>;
    fn save(&self, id: &str, doc: &D) -> Result<(), String>;
    fn delete(&self, id: &str) -> Result<(), String>;
}

pub struct FsDocumentService {
    store_dir: PathBuf,
}

impl FsDocumentService {
    pub fn new(store_dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&store_dir).map_err(|e| format!("创建存储目录失败: {}", e))?;
        Ok(Self { store_dir })
    }

    fn file_path(&self, id: &str) -> PathBuf {
        self.store_dir.join(format!("{}.json", id))
    }
}

impl<D> DocumentService<D> for FsDocumentService
where D: Serialize + DeserializeOwned,
{
    fn list(&self) -> Result<Vec<String>, String> {
        let mut ids = Vec::new();
        let entries = fs::read_dir(&self.store_dir).map_err(|e| format!("读取目录失败: {}", e))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("读取条目失败: {}", e))?;
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "json") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    ids.push(stem.to_string());
                }
            }
        }
        Ok(ids)
    }

    fn read(&self, id: &str) -> Result<D, String> {
        let path = self.file_path(id);
        let content = fs::read_to_string(&path).map_err(|e| format!("读取文件失败: {}", e))?;
        serde_json::from_str(&content).map_err(|e| format!("解析 JSON 失败: {}", e))
    }

    fn save(&self, id: &str, doc: &D) -> Result<(), String> {
        let path = self.file_path(id);
        let content = serde_json::to_string_pretty(doc).map_err(|e| format!("序列化失败: {}", e))?;
        fs::write(&path, content).map_err(|e| format!("写入文件失败: {}", e))
    }

    fn delete(&self, id: &str) -> Result<(), String> {
        let path = self.file_path(id);
        fs::remove_file(&path).map_err(|e| format!("删除文件失败: {}", e))
    }
}

pub struct MemDocumentService<D> {
    store: RefCell<HashMap<String, D>>,
}

impl<D> Default for MemDocumentService<D> {
    fn default() -> Self { Self { store: RefCell::new(HashMap::new()) } }
}

impl<D> MemDocumentService<D> {
    pub fn new() -> Self { Self::default() }
}

impl<D> DocumentService<D> for MemDocumentService<D>
where D: Clone + Serialize + DeserializeOwned,
{
    fn list(&self) -> Result<Vec<String>, String> {
        let mut ids: Vec<String> = self.store.borrow().keys().cloned().collect();
        ids.sort();
        Ok(ids)
    }
    fn read(&self, id: &str) -> Result<D, String> {
        self.store.borrow().get(id).cloned().ok_or_else(|| format!("文档不存在: {}", id))
    }
    fn save(&self, id: &str, doc: &D) -> Result<(), String> {
        self.store.borrow_mut().insert(id.to_string(), doc.clone());
        Ok(())
    }
    fn delete(&self, id: &str) -> Result<(), String> {
        self.store.borrow_mut().remove(id);
        Ok(())
    }
}
