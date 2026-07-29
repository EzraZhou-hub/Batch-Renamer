use regex::Regex;
use serde::{Deserialize, Serialize};

use super::file_entry::FileEntry;
use crate::error::Result;

/// 重命名规则。使用 `#[serde(tag = "type", content = "params")]`，
/// 序列化形如 `{ "type": "Replace", "params": { "from": "...", "to": "..." } }`，
/// 与前端的 discriminated union 一一对应。
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type", content = "params")]
pub enum Rule {
    /// 文本替换：把 `from` 出现的所有位置替换为 `to`。
    Replace { from: String, to: String },
    /// 追加日期：按 `format`（chrono 格式串，如 `%Y%m%d`）生成日期，
    /// `position` 为 `"prefix"` 或 `"suffix"`。
    AddDate { position: String, format: String },
    /// 序号：从 `start` 起、步长 `step`，按 `index` 计算数字并零填充到 `width` 位。
    /// 该规则会用序号覆盖原 stem。
    Sequence { start: u32, width: usize, step: u32 },
    /// 正则替换：`pattern` 编译为正则，`template` 中可用 `$1`、`$2` 引用捕获组。
    Regex { pattern: String, template: String },
    /// 删除字符：从 stem 中删除 `chars` 中出现的每一个字符。
    RemoveChars { chars: String },
}

/// 按顺序对 `entry` 应用规则链，返回 `{新stem}.{ext}`。
///
/// - `index` 为文件在列表中的位置（从 0 开始），供 `Sequence` 使用。
/// - 规则依次作用于 stem；最终拼接扩展名。
/// - 返回 `Result`：正则编译失败等会向上传递。
pub fn apply_rules(entry: &FileEntry, rules: &[Rule], index: usize) -> Result<String> {
    let mut stem = entry.stem.clone();

    for rule in rules {
        match rule {
            Rule::Replace { from, to } => {
                stem = stem.replace(from.as_str(), to.as_str());
            }
            Rule::AddDate { position, format } => {
                let date = chrono::Local::now().format(format).to_string();
                stem = match position.as_str() {
                    "suffix" => format!("{}{}", stem, date),
                    _ => format!("{}{}", date, stem), // 默认 / "prefix" 均作前缀
                };
            }
            Rule::Sequence { start, width, step } => {
                let num = start + (index as u32) * step;
                stem = format!("{:0>1$}", num, width);
            }
            Rule::Regex { pattern, template } => {
                let re = Regex::new(pattern.as_str())?;
                stem = re.replace_all(stem.as_str(), template.as_str()).into_owned();
            }
            Rule::RemoveChars { chars } => {
                stem = stem
                    .chars()
                    .filter(|c| !chars.contains(*c))
                    .collect::<String>();
            }
        }
    }

    if entry.ext.is_empty() {
        Ok(stem)
    } else {
        Ok(format!("{}.{}", stem, entry.ext))
    }
}
