//! AI提示词生成器 —— 数据模型

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: String,
    pub title: String,
    pub user_sections: Vec<UserSection>,
    pub fixed_template: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSection {
    pub var_name: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PromptStore {
    pub prompts: Vec<PromptTemplate>,
}

impl PromptTemplate {
    pub fn new(title: String) -> Self {
        let now = chrono_now();
        Self {
            id: uuid_v4(), title,
            user_sections: Vec::new(),
            fixed_template: String::new(),
            created_at: now.clone(), updated_at: now,
        }
    }

    pub fn touch(&mut self) { self.updated_at = chrono_now(); }
}

fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let a = (nanos >> 96) as u32;
    let b = ((nanos >> 64) & 0xFFFF) as u16;
    let c = ((nanos >> 48) & 0x0FFF) as u16 | 0x4000;
    let d = ((nanos >> 32) & 0x3FFF) as u16 | 0x8000;
    let e = ((nanos >> 16) & 0xFFFF) as u16;
    let f = (nanos & 0xFFFF_FFFF_FFFF) as u64;
    format!("{:08x}-{:04x}-{:04x}-{:04x}-{:04x}{:012x}", a, b, c, d, e, f)
}

fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let days = secs / 86400;
    let time_secs = secs % 86400;
    let hours = time_secs / 3600;
    let minutes = (time_secs % 3600) / 60;
    let seconds = time_secs % 60;
    let (year, month, day) = days_to_ymd(days as i64);
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", year, month, day, hours, minutes, seconds)
}

fn days_to_ymd(mut days: i64) -> (i64, u32, u32) {
    days += 719468;
    let era = if days >= 0 { days } else { days - 146096 } / 146097;
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}
