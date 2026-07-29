use std::fmt;

/// 应用统一错误类型。
///
/// 设计说明：覆盖 IO、正则、冲突、非法字符四类错误。
/// Tauri 命令返回 `Result<T, AppError>` 时，错误会被序列化为字符串发给前端。
#[derive(Debug)]
pub enum AppError {
    /// 文件系统 / IO 错误（包含 Tauri 路径解析错误，统一映射到此变体）。
    Io(std::io::Error),
    /// 正则表达式编译 / 解析错误。
    Regex(regex::Error),
    /// 冲突：多个文件重命名后指向同一路径，或日志已被撤销等逻辑冲突。
    Conflict(String),
    /// 非法字符：新文件名包含操作系统不允许的字符。
    /// （预览 / 执行中以 `valid = false` 标记，保留此变体作为错误 API 的一部分。）
    #[allow(dead_code)]
    IllegalChar(char),
}

pub type Result<T> = std::result::Result<T, AppError>;

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "IO 错误: {}", e),
            AppError::Regex(e) => write!(f, "正则错误: {}", e),
            AppError::Conflict(msg) => write!(f, "冲突: {}", msg),
            AppError::IllegalChar(c) => write!(f, "非法字符: {:?}", c),
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}

impl From<regex::Error> for AppError {
    fn from(e: regex::Error) -> Self {
        AppError::Regex(e)
    }
}

impl From<tauri::Error> for AppError {
    fn from(e: tauri::Error) -> Self {
        AppError::Io(std::io::Error::other(e.to_string()))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Io(std::io::Error::other(e.to_string()))
    }
}

/// Tauri 命令的错误必须实现 `Serialize`，这里序列化为可读字符串。
impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
