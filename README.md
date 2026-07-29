<div align="center">

# 批量重命名 · Batch Renamer

一个基于 **Tauri 2 + Vue 3 + Rust** 的桌面端批量文件重命名工具，主打规则链组合、实时预览与可撤销的事务化执行，配以暗色玻璃拟态（Liquid Glass）界面。

![Tauri](https://img.shields.io/badge/Tauri-2.0-FFC131?logo=tauri&logoColor=white)
![Vue](https://img.shields.io/badge/Vue-3.5-42B883?logo=vue.js&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-5.6-3178C6?logo=typescript&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2021-DEA584?logo=rust&logoColor=white)
![Element Plus](https://img.shields.io/badge/Element_Plus-2.14-409EFF?logo=element&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-blue)

</div>

---

## 📸 截图

![Batch Renamer](desk.png)

## ✨ 功能特性

- **5 种重命名规则**，可自由组合成规则链，按顺序叠加作用
- **实时预览**：编辑规则即刷新结果，自动检测命名冲突与非法字符
- **拖放加载**：支持文件 / 文件夹拖入，或对话框选择
- **事务化执行**：执行前先写日志（Write-Ahead Logging），中途崩溃仍可撤销
- **一键撤销**：按事务反向重命名，把新名改回旧名
- **历史管理**：查看每条重命名记录，支持撤销与删除
- **跨盘符安全**：跨设备重命名自动降级为 copy + remove
- **沉浸式界面**：暗色玻璃拟态 + 液态玻璃材质 + Three.js 粒子空状态 + 按钮动态特效

### 规则类型

| 规则 | 说明 | 示例参数 |
| --- | --- | --- |
| **替换 Replace** | 把出现过的文本全部替换为另一段文本 | `img` -> `photo` |
| **追加日期 AddDate** | 按 chrono 格式生成日期，作前缀 / 后缀 | `%Y%m%d` · 前缀 |
| **序号 Sequence** | 从 `start` 起、步长 `step`，零填充到 `width` 位 | 起 `1` · 步长 `1` · 位数 `3` -> `001` |
| **正则 Regex** | 正则匹配并用模板替换，支持 `$1` `$2` 捕获组 | `(\d+)` -> `IMG_$1` |
| **删除字符 RemoveChars** | 从文件名中删除指定字符集合中的每个字符 | `-_.` |

> 规则仅作用于文件名主体（stem），扩展名保持不变；多条规则按顺序依次叠加。

## 🛠 技术栈

**前端** - Vue 3.5（`<script setup>`）· TypeScript 5.6 · Vite 6 · Pinia · Element Plus · Three.js · VueUse

**后端** - Rust 2021 · Tauri 2 · serde / serde_json · regex · walkdir · chrono · uuid

## 🚀 快速开始

### 前置要求

- [Node.js](https://nodejs.org/) ≥ 18
- [Rust](https://www.rust-lang.org/tools/install)（stable 工具链）
- 系统依赖：Windows 已自带 WebView2；macOS / Linux 请参考 [Tauri 前置条件](https://tauri.app/start/prerequisites/)

### 开发运行

```bash
# 1. 克隆仓库
git clone https://github.com/EzraZhou-hub/Batch-Renamer.git
cd Batch-Renamer

# 2. 安装前端依赖
npm install

# 3. 启动开发模式（同时拉起 Tauri 桌面窗口）
npm run tauri dev
```

### 构建发布

```bash
# 生成当前平台的可执行安装包（输出至 src-tauri/target/release/bundle/）
npm run tauri build
```

## 📖 使用说明

1. 拖入文件 / 文件夹，或点击「选择文件」「选择文件夹」
2. 在左侧「规则链」中添加一条或多条规则并填写参数
3. 右侧预览区实时显示新文件名与状态（正常 / 冲突 / 非法字符）
4. 点击右上角「执行重命名」，完成后文件即被批量改名
5. 需要回退时点击「撤销历史」，对指定记录执行「撤销」或「删除」

## 🏗 项目结构

```
batch-renamer/
├── src/                          # 前端 (Vue 3)
│   ├── components/
│   │   ├── MainLayout.vue        # 主布局 + 历史抽屉
│   │   ├── DropZone.vue          # 添加文件区（液态玻璃）
│   │   ├── RulePanel.vue         # 规则链编辑
│   │   ├── PreviewTable.vue      # 重命名预览表
│   │   ├── EmptyHero.vue         # 空状态（粒子场）
│   │   └── ParticleField.vue     # Three.js 粒子背景
│   ├── composables/              # useFileDrop / useFilePick
│   ├── stores/renamer.ts         # Pinia 全局状态
│   ├── styles/glass.css         # 玻璃拟态 / 液态玻璃样式
│   └── types/index.ts            # 前后端共享类型
├── src-tauri/                    # 后端 (Rust)
│   └── src/
│       ├── commands/             # Tauri 命令：load / preview / execute / undo / delete_history
│       ├── core/
│       │   ├── rule_engine.rs    # 规则定义与应用
│       │   ├── journal.rs        # 事务日志读写 / 删除
│       │   └── file_entry.rs     # 文件条目与计划
│       └── lib.rs                # 命令注册
└── tauri.conf.json
```

## 🧠 架构设计

- **规则链**：`apply_rules` 从文件名主体（stem）出发，按顺序应用每条规则，最后拼接扩展名，得到新文件名。
- **防抖预览**：前端监听规则（深度）与文件列表变化，防抖 300ms 后调用后端 `preview` 刷新预览。
- **写前日志（WAL）**：`execute` 先生成 `TransactionLog` 并写入 `AppData/logs/` 目录，再循环执行 `std::fs::rename`；即便执行中途崩溃，日志仍可作为撤销凭据。
- **撤销**：按日志中 `(旧路径, 新路径)` 的反向 `(新 -> 旧)` 重命名，并将日志标记为 `undone`。
- **冲突与合法性**：执行前重新统计新路径重复数与非法字符（Windows 下为 `\/:*?"<>|`），冲突 / 非法项跳过并计入失败。
- **跨盘符降级**：`rename` 遇到 `CrossesDevices` 时自动退化为 `copy` + `remove`，保证跨盘符重命名成功。

## 📦 技术依赖

| 端 | 依赖 |
| --- | --- |
| 前端 | vue · element-plus · pinia · three · @vueuse/core · @tauri-apps/api |
| 后端 | tauri · serde · serde_json · regex · walkdir · chrono · uuid |

## 📄 License

本项目基于 [MIT License](LICENSE) 开源。

Copyright © 2026 昼眠听雨
