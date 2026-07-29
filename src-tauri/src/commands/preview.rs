use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::core::file_entry::{FileEntry, FilePlan};
use crate::core::rule_engine::{apply_rules, Rule};
use crate::error::Result;

/// 预览：纯计算，绝不动磁盘。对每个条目应用规则链，并标记冲突 / 非法字符。
#[tauri::command(rename_all = "snake_case")]
pub fn preview(entries: Vec<FileEntry>, rules: Vec<Rule>) -> Result<Vec<FilePlan>> {
    // 1. 计算每个条目的新文件名
    let mut plans: Vec<FilePlan> = Vec::with_capacity(entries.len());
    for (i, entry) in entries.iter().enumerate() {
        let new_name = apply_rules(entry, &rules, i)?;
        plans.push(FilePlan {
            entry: entry.clone(),
            new_name,
            conflict: false,
            valid: true,
        });
    }

    // 2. 冲突检测：统计「新完整路径」出现次数，>1 即冲突
    let mut counts: HashMap<PathBuf, u32> = HashMap::new();
    for p in &plans {
        let new_path = new_full_path(&p.entry.path, &p.new_name);
        *counts.entry(new_path).or_default() += 1;
    }
    for p in plans.iter_mut() {
        let new_path = new_full_path(&p.entry.path, &p.new_name);
        if counts.get(&new_path).copied().unwrap_or(0) > 1 {
            p.conflict = true;
        }
    }

    // 3. 非法字符检测：标记 valid
    for p in plans.iter_mut() {
        if illegal_char(&p.new_name).is_some() {
            p.valid = false;
        }
    }

    Ok(plans)
}

/// 拼接新完整路径：保留原目录，替换文件名。
fn new_full_path(old_path: &Path, new_name: &str) -> PathBuf {
    match old_path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.join(new_name),
        _ => PathBuf::from(new_name),
    }
}

/// 检测文件名中的非法字符。Windows 检测 `\/:*?"<>|`，Unix 检测 `/` 与空字符。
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
