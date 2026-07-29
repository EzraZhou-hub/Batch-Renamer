use std::collections::HashSet;
use std::path::PathBuf;

use walkdir::WalkDir;

use crate::core::file_entry::FileEntry;
use crate::error::Result;

/// 加载文件：递归遍历传入路径，过滤目录并去重，返回 `Vec<FileEntry>`。
#[tauri::command(rename_all = "snake_case")]
pub fn load_files(paths: Vec<PathBuf>) -> Result<Vec<FileEntry>> {
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut entries: Vec<FileEntry> = Vec::new();

    for root in &paths {
        for item in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
            if !item.file_type().is_file() {
                continue;
            }
            let path: PathBuf = item.into_path();
            // 去重：同一文件重复加入时忽略
            if !seen.insert(path.clone()) {
                continue;
            }
            entries.push(FileEntry::from_path(path));
        }
    }

    Ok(entries)
}
