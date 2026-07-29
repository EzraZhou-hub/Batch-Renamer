use tauri::AppHandle;

use crate::core::journal::{
    delete_transaction, find_transaction, load_all_transactions, save_transaction, TransactionLog,
};
use crate::error::{AppError, Result};

use super::execute::{rename_with_fallback, ExecuteResult};

/// 读取所有历史事务日志（供前端「撤销历史」面板使用）。
#[tauri::command(rename_all = "snake_case")]
pub fn load_history(app: AppHandle) -> Result<Vec<TransactionLog>> {
    load_all_transactions(&app)
}

/// 撤销指定事务：按 (新路径 -> 旧路径) 反向重命名，并将日志标记为 `undone = true`。
#[tauri::command(rename_all = "snake_case")]
pub fn undo(app: AppHandle, tx_id: String) -> Result<ExecuteResult> {
    let mut tx = find_transaction(&app, &tx_id)?
        .ok_or_else(|| AppError::Conflict(format!("事务 {} 不存在", tx_id)))?;

    if tx.undone {
        return Err(AppError::Conflict(format!("事务 {} 已被撤销", tx_id)));
    }

    let mut success = 0usize;
    let mut failed = 0usize;

    // 反向重命名：mapping 中 (old, new) -> 把 new 改回 old
    for (old, new) in &tx.mapping {
        match rename_with_fallback(new, old) {
            Ok(()) => success += 1,
            Err(_) => failed += 1, // 该文件可能未实际重命名，忽略并计入失败
        }
    }

    // 写回日志，标记已撤销
    tx.undone = true;
    save_transaction(&app, &tx)?;

    Ok(ExecuteResult {
        success,
        failed,
        tx_id: tx.id.clone(),
    })
}

/// 删除指定事务的历史日志记录（仅删除日志，不影响磁盘上已重命名的文件）。
#[tauri::command(rename_all = "snake_case")]
pub fn delete_history(app: AppHandle, tx_id: String) -> Result<()> {
    delete_transaction(&app, &tx_id)
}
