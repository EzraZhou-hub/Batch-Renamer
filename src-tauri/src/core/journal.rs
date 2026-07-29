use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use super::rule_engine::Rule;
use crate::error::Result;

/// 一次重命名事务的日志记录。
///
/// 执行前即写入磁盘（架构原则：执行先写日志），即便应用中途崩溃也留有可撤销的凭据。
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TransactionLog {
    /// 事务唯一 ID（UUID 字符串）。
    pub id: String,
    /// 创建时间戳（Unix 秒）。
    pub timestamp: i64,
    /// 本次事务所用的规则链（留档）。
    pub rules: Vec<Rule>,
    /// (旧路径, 新路径) 映射；撤销时按 (新路径, 旧路径) 反向执行。
    pub mapping: Vec<(PathBuf, PathBuf)>,
    /// 是否已被撤销。
    pub undone: bool,
}

impl TransactionLog {
    /// 日志文件名：`tx_{timestamp}_{id}.json`。
    fn file_name(&self) -> String {
        format!("tx_{}_{}.json", self.timestamp, self.id)
    }
}

/// 解析 `AppData/logs` 目录路径，不存在则创建。
fn logs_dir(app: &AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_data_dir()?.join("logs");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// 将事务写入 `AppData/logs/tx_{timestamp}_{id}.json`，返回写入路径。
///
/// 注意：文件名由 `id` + `timestamp` 决定，因此对同一事务再次调用即为覆盖写回（撤销时复用）。
pub fn save_transaction(app: &AppHandle, tx: &TransactionLog) -> Result<PathBuf> {
    let dir = logs_dir(app)?;
    let path = dir.join(tx.file_name());
    let json = serde_json::to_string_pretty(tx)?;
    std::fs::write(&path, json)?;
    Ok(path)
}

/// 读取所有事务日志，按时间戳升序返回。目录不存在时返回空列表。
pub fn load_all_transactions(app: &AppHandle) -> Result<Vec<TransactionLog>> {
    let dir = app.path().app_data_dir()?.join("logs");
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut logs = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let path: PathBuf = entry.path();
        if !is_tx_json(&path) {
            continue;
        }
        match std::fs::read_to_string(&path) {
            Ok(content) => match serde_json::from_str::<TransactionLog>(&content) {
                Ok(tx) => logs.push(tx),
                Err(_) => continue, // 跳过损坏的日志文件
            },
            Err(_) => continue,
        }
    }

    logs.sort_by_key(|tx| tx.timestamp);
    Ok(logs)
}

/// 按 ID 查找单个事务。
pub fn find_transaction(app: &AppHandle, tx_id: &str) -> Result<Option<TransactionLog>> {
    Ok(load_all_transactions(app)?.into_iter().find(|tx| tx.id == tx_id))
}

/// 按 ID 删除单条事务日志文件（仅删除日志，不触碰磁盘上已重命名的实际文件）。
///
/// 通过读取文件内容比对 `id`（而非依赖文件名），避免文件名被篡改时误删他者。
/// 未找到对应记录时静默返回（幂等）。
pub fn delete_transaction(app: &AppHandle, tx_id: &str) -> Result<()> {
    let dir = app.path().app_data_dir()?.join("logs");
    if !dir.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let path: PathBuf = entry.path();
        if !is_tx_json(&path) {
            continue;
        }
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(tx) = serde_json::from_str::<TransactionLog>(&content) {
                if tx.id == tx_id {
                    std::fs::remove_file(&path)?;
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

fn is_tx_json(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()) == Some("json")
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with("tx_"))
            .unwrap_or(false)
}
