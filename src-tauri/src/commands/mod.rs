//! Tauri 命令实现：加载、预览、执行、撤销。

pub mod execute;
pub mod load;
pub mod preview;
pub mod undo;

pub use execute::execute;
pub use load::load_files;
pub use preview::preview;
pub use undo::{delete_history, load_history, undo};
