use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// 一个待处理的文件条目。
///
/// 字段说明：
/// - `path`: 文件完整路径。
/// - `name`: 完整文件名（含扩展名）。
/// - `stem`: 不含扩展名的主名。
/// - `ext`: 扩展名（不含前导点；无扩展名时为空字符串）。
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub stem: String,
    pub ext: String,
}

impl FileEntry {
    /// 从路径构造 `FileEntry`，自动拆分 stem / ext。
    pub fn from_path(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();

        // 注意：使用 `file_stem` 与 `extension`，能正确处理 "archive.tar.gz" 这类多点名。
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default();

        FileEntry { path, name, stem, ext }
    }
}

/// 一条重命名计划：原始条目 + 计算后的新文件名 + 冲突 / 合法性标记。
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FilePlan {
    pub entry: FileEntry,
    pub new_name: String,
    /// true 表示与其他计划的新路径冲突。
    pub conflict: bool,
    /// true 表示新文件名合法（不含非法字符）。
    pub valid: bool,
}
