use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::AppHandle;

use crate::core::file_entry::FilePlan;
use crate::core::journal::{save_transaction, TransactionLog};
use crate::core::rule_engine::Rule;
use crate::error::{AppError, Result};

/// 执行结果。
#[derive(Serialize)]
pub struct ExecuteResult {
    pub success: usize,
    pub failed: usize,
    pub tx_id: String,
}

/// 执行重命名。
///
/// 顺序（架构原则：执行先写日志）：
/// 1. 重新校验冲突 / 合法性（防止前端数据过期）。
/// 2. 生成 `TransactionLog` 并先写入日志 JSON。
/// 3. 循环 `std::fs::rename`；跨盘符（`CrossesDevices`）降级为 copy + remove。
#[tauri::command(rename_all = "snake_case")]
pub fn execute(app: AppHandle, plans: Vec<FilePlan>, rules: Vec<Rule>) -> Result<ExecuteResult> {
    // 1. 重新校验：统计新路径冲突 + 非法字符
    let mut counts: HashMap<PathBuf, u32> = HashMap::new();
    for p in &plans {
        let new_path = new_full_path(&p.entry.path, &p.new_name);
        *counts.entry(new_path).or_default() += 1;
    }

    let is_executable = |p: &FilePlan| -> bool {
        let new_path = new_full_path(&p.entry.path, &p.new_name);
        let conflict = counts.get(&new_path).copied().unwrap_or(0) > 1;
        let valid = illegal_char(&p.new_name).is_none();
        !conflict && valid
    };

    // 2. 生成事务日志（仅含可执行计划的映射），先写盘
    let mapping: Vec<(PathBuf, PathBuf)> = plans
        .iter()
        .filter(|p| is_executable(p))
        .map(|p| (p.entry.path.clone(), new_full_path(&p.entry.path, &p.new_name)))
        .collect();

    let tx = TransactionLog {
        id: uuid::Uuid::new_v4().to_string(),
        timestamp: chrono::Local::now().timestamp(),
        rules,
        mapping,
        undone: false,
    };
    save_transaction(&app, &tx)?;

    // 3. 执行重命名
    let mut success = 0usize;
    let mut failed = 0usize;

    for p in &plans {
        if !is_executable(p) {
            failed += 1; // 跳过非法 / 冲突项，计入失败
            continue;
        }
        let from = &p.entry.path;
        let to = new_full_path(from, &p.new_name);
        match rename_with_fallback(from, &to) {
            Ok(()) => success += 1,
            Err(_) => failed += 1,
        }
    }

    Ok(ExecuteResult {
        success,
        failed,
        tx_id: tx.id,
    })
}

/// 重命名，跨盘符时降级为 copy + remove。
pub(crate) fn rename_with_fallback(from: &Path, to: &Path) -> Result<()> {
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::CrossesDevices || e.raw_os_error() == Some(18) => {
            std::fs::copy(from, to)?;
            std::fs::remove_file(from)?;
            Ok(())
        }
        Err(e) => Err(AppError::Io(e)),
    }
}

fn new_full_path(old_path: &Path, new_name: &str) -> PathBuf {
    match old_path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.join(new_name),
        _ => PathBuf::from(new_name),
    }
}

fn illegal_char(name: &str) -> Option<char> {
    #[cfg(windows)]
    {
        name.chars().find(|&c| "\\/:*?\"<>|".contains(c))
    }
    #[cfg(not(windows))]
    {
        name.chars().find(|&c| c == '/' || c == '\0')
    }
}
