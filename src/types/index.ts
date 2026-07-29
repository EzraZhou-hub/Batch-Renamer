// 前端类型定义，与 Rust 侧 serde 表示一一对应。

/** 文件条目。`path` 为完整路径，`ext` 不含前导点。 */
export interface FileEntry {
  path: string;
  name: string;
  stem: string;
  ext: string;
}

/**
 * 规则链。对应 Rust 的 `#[serde(tag = "type", content = "params")]` 枚举，
 * 序列化形如 `{ type: "Replace", params: { from, to } }`。
 */
export type Rule =
  | { type: "Replace"; params: { from: string; to: string } }
  | { type: "AddDate"; params: { position: "prefix" | "suffix"; format: string } }
  | { type: "Sequence"; params: { start: number; width: number; step: number } }
  | { type: "Regex"; params: { pattern: string; template: string } }
  | { type: "RemoveChars"; params: { chars: string } };

/** 规则类型枚举，供下拉选择使用。 */
export type RuleType = Rule["type"];

/** 一条重命名计划。 */
export interface FilePlan {
  entry: FileEntry;
  new_name: string;
  conflict: boolean;
  valid: boolean;
}

/** 一次重命名事务的日志。`mapping` 为 [旧路径, 新路径] 元组数组。 */
export interface TransactionLog {
  id: string;
  timestamp: number;
  rules: Rule[];
  mapping: [string, string][];
  undone: boolean;
}

/** 执行 / 撤销命令的返回结果。 */
export interface ExecuteResult {
  success: number;
  failed: number;
  tx_id: string;
}
