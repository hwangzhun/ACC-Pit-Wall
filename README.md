# ACC 赛事服务器配置工具 (ACC Pitwall)

![Logo](https://cdn.jsdelivr.net/gh/hwangzhun/ACC-Pit-Wall@main/src/assets/logo-horizontal-black.svg)

<div align="center">

![Version](https://img.shields.io/badge/version-3.1.0--beta.7-blue.svg)
![License](https://img.shields.io/badge/license-MIT-green.svg)
![Vue](https://img.shields.io/badge/Vue-3.5+-4FC08D?logo=vue.js&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2.0+-FFC131?logo=tauri&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-5.7+-3178C6?logo=typescript&logoColor=white)

[中文版](#中文版-chinese) | [English](#english-version)

</div>

这是一个面向 **Assetto Corsa Competizione (ACC)** 游戏服务器的现代化配置工具。旨在简化复杂的配置文件编辑流程，提供直观的图形化界面，并支持一键远程部署，让赛事服务器的搭建与管理变得前所未有的简单。

A modern configuration tool for **Assetto Corsa Competizione (ACC)** game servers. Designed to simplify the complex process of editing configuration files, it provides an intuitive graphical interface and supports one-click remote deployment.

---

## 中文版 (Chinese)

桌面版 **3.1.0-beta.7** 已内置 **Agent 1.3.0**。首次通过 SSH 自动部署并配对，之后直接连接 Agent。已配对的 1.2.0、1.2.1 或 1.2.2 服务器可在「部署」页停止 ACC，保持 Agent 在线，点击「升级 Agent」更新至 1.3.0。详见 [首次部署指南](agent/README.md) 和 [测试记录](agent/VERIFICATION.md)。

### ✨ 功能特性

- 🛠️ **全方位配置管理**：可视化编辑所有 7 个核心 ACC 配置文件，告别手动修改 JSON 的烦恼。
- 💾 **预设系统**：一键保存/加载赛事配置，支持多套方案快速切换，轻松应对不同赛事需求。
- 🚀 **Agent 远程部署**：通过 HTTPS/WSS 管理专服、同步配置和查看任务记录。
- 📊 **LFM BOP 集成**：自动获取并导入最新的 LFM (Low Fuel Motorsport) BOP 数据。
- ⏱️ **赛事监控**　F11 进入大屏。Agent 1.3.0 优先读取专服控制台，独立接收本机 UDP 天气。日志回退时数据可能延迟，赛后可核对官方成绩。
- 🏁 **比赛结果下载**：支持从服务器远程获取比赛结果文件。
- 🌍 **国际化支持**：内置中英文切换，适配全球玩家。

### 🚀 快速开始

#### 📥 下载与安装 (推荐)
如果您只是想使用本工具，可以直接下载预编译的安装包：
1. 前往 [Releases](https://github.com/hwangzhun/ACC-Pit-Wall/releases) 页面。
2. 下载最新的 `.exe` 安装程序并运行。
**注意**：目前仅支持 Windows 操作系统。

#### 🛠️ 开发与源码构建
1. **前置要求**：Node.js (v18+), npm/yarn, Rust 环境 (仅桌面版构建需要)。
2. **安装依赖**：`npm install`
3. **运行**：`npm run dev` (Web) 或 `npm run tauri dev` (桌面版)。
4. **构建**：`npm run build` 或 `npm run tauri build`。

### 📘 使用指南

1. **基础配置**：在各个表单页面填写服务器参数，字段均有详细说明。
2. **参赛名单管理 (Entrylist)**：
   - **手动添加**：直接编辑车队及车手信息。
   - **CSV 导入（推荐）**：支持批量导入，软件会根据 CSV 中的**队伍名称**自动进行编队。详细格式请参考 [CSV 导入指南 (Entrylist_CSV_Guide.md)](Entrylist_CSV_Guide.md)。
   - **JSON 导入（高级）**：用于结构化备份恢复，导入完整 Entrylist JSON 文件。
   - **对照表**：详情参考 [id_reference.md](id_reference.md)。
3. **BOP 设置**：手动调整或一键导入 LFM BOP 数据。
4. **远程部署**。完整解压客户端，在「部署 → 添加服务器」选择「首次部署」，输入 Windows 服务器 SSH 管理员信息，点击「部署并配对」后核对主机指纹。新服部署赛事配置后启动，已有服先拉取配置。默认 Agent 端口为 TCP 9843。
5. **已有 Agent**。已配对的服务器可以直接选择。新设备选择「已有配对码」，填写服务器地址、端口和一次性配对信息。日常管理只使用 Agent。客户端不再读取或写入旧 SSH 档案，历史文件可能含明文密码，仍保留在本机。
6. [测试范围](agent/VERIFICATION.md) · [SDK 调研](agent/SDK.md)

---

## English Version

### ✨ Features

- 🛠️ **Comprehensive Config Management**: Visually edit all 7 core ACC config files.
- 💾 **Preset System**: Save/load race configurations with one click for quick switching.
- 🚀 **Agent Remote Deployment**: Push configurations directly to a remote Windows server.
- 📊 **LFM BOP Integration**: Automatically fetch and import the latest LFM BOP data.
- 🏁 **Race Results Download**: Fetch race result files from the remote server.
- 🌍 **Internationalization**: Built-in English/Chinese support.

### � Quick Start

#### 📥 Download & Install (Recommended)
1. Go to the [Releases](https://github.com/hwangzhun/ACC-Pit-Wall/releases) page.
2. Download and run the latest `.exe` installer.
**Note**: Currently supports Windows only.

#### 🛠️ Development & Build
1. **Prerequisites**: Node.js (v18+), npm/yarn, Rust (for desktop build).
2. **Install**: `npm install`
3. **Run**: `npm run dev` (Web) or `npm run tauri dev` (Desktop).
4. **Build**: `npm run build` or `npm run tauri build`.

### 📘 User Guide

1. **Basic Config**: Fill in server parameters in form pages with detailed descriptions.
2. **Entrylist Management**:
   - **Manual Entry**: Directly add/edit team and driver info.
   - **CSV Import (Recommended)**: Batch import with **auto-grouping** based on team names. See the [CSV Import Guide (Entrylist_CSV_Guide.md)](Entrylist_CSV_Guide.md) for details.
   - **JSON Import (Advanced)**: For structured backup and restore of full Entrylist JSON files.
   - **Reference**: See [id_reference.md](id_reference.md).
3. **BOP Settings**: Manually adjust or import LFM BOP data.
4. **Remote deployment**. Extract the desktop ZIP. In Deploy, enter the Windows SSH administrator details and verify the host key. The app installs ACC and Agent, then pairs automatically. Allow direct access to TCP 9843 from the management PC. See the [setup guide](agent/README.md).
5. **Existing Agent**. Select a paired server or choose **Use a pairing code** on a new device. To upgrade a paired 1.2.0, 1.2.1 or 1.2.2 server, stop ACC, leave Agent running and select **Upgrade Agent** in Deploy. The upgrade uses SSH and keeps the original device permissions. The app leaves legacy SSH profiles untouched. Those files may still contain plaintext credentials.
6. **Live Timing**. Select a paired Agent 1.3.0, open Live Timing and click a car to inspect recorded laps. F11 opens the wall view. Esc exits. Timing uses the ACC console with a buffered log fallback. Enable serverDiagnosticsUdpPort for local weather. Missing readings show a dash and weather settings are labeled separately. Enable `dumpLeaderboards` to review completed P, Q and R sessions. See [data sources and limitations](agent/SDK.md).
7. [Verification](agent/VERIFICATION.md) · [SDK notes](agent/SDK.md)

---

## 🛠️ 技术栈 / Tech Stack

- **Frontend**: Vue 3 + TypeScript + Element Plus + Vite
- **Desktop**: Tauri (Rust-based)
- **Service**: Rust / Axum / Tokio / SQLite / WinSW

### 📦 第三方组件 / Third-party component

- [WinSW 2.12.0](https://github.com/winsw/winsw/releases/tag/v2.12.0) 用于将 `accServer.exe` 包装为 Windows 服务，采用 MIT 许可证；许可证副本位于 `src-tauri/resources/LICENSE-WinSW.txt`。
- 内置 `WinSW-x64.exe` 的 SHA-256 为 `05b82d46ad331cc16bdc00de5c6332c1ef818df8ceefcd49c726553209b3a0da`。

## 📂 项目结构 / Structure

```text
.
├── src/                 # Frontend source (Components, Services, Utils, Views, i18n)
├── src-tauri/           # Tauri desktop code (Rust)
├── agent/               # Windows Agent, HTTPS/WSS client, setup and tests
├── public/              # Static assets
└── id_reference.md      # ID lookup tables & CSV guide
```

## 更新日志  / Updatelog

### V2.0.5 - 2026/8/16
- 重构预设管理工作流，新增侧栏快速切换、当前预设状态、配置摘要与差异对比，并支持保存修改、另存为及恢复已保存版本。
- 新增未保存修改检测与切换保护，可在切换预设前选择保存、放弃或取消；密码字段仅提示发生变化，不显示具体内容。
- 加强预设文件安全性，统一校验预设名称，并阻止空名称、重复预设及文件名清理后产生的冲突，避免误覆盖、误删除或误重命名。
- 将远程 ACC Server 改为由固定的 Windows 服务托管，支持部署时自动安装或更新、稳定启停与状态检测，并兼容旧版进程的平滑迁移。
- 完善部署前检查、管理员权限提示、内置 WinSW 完整性校验及主程序同目录 `acc-server.zip` 自动识别，并新增配置差异与 Windows 服务相关测试。

---

- Reworked the preset management workflow with sidebar quick switching, active preset status, configuration summaries and comparisons, plus save, save-as, and restore actions.
- Added unsaved-change detection and switch protection, allowing edits to be saved, discarded, or kept before changing presets; password changes are reported without exposing their values.
- Strengthened preset file safety with consistent name validation and protection against empty names, duplicates, and sanitized filename collisions that could overwrite, delete, or rename another preset.
- Moved remote ACC Server management to a fixed Windows service with automatic installation or refresh during deployment, reliable start/stop/status operations, and migration support for legacy processes.
- Improved deployment preflight checks, administrator permission guidance, embedded WinSW integrity verification, and automatic detection of `acc-server.zip` beside the application, with added tests for configuration diffs and Windows service handling.

### V2.0.4 - 2026/7/17
- 全面优化赛事、服务器、辅助规则及预设管理页面，新增配置摘要、状态提示与更清晰的空状态展示。
- 重构赛事规则配置，统一以分钟显示时间参数，并根据强制进站、加油及车手数量自动处理关联选项。
- 增强 BOP 管理，支持赛道、车辆组别、关键词及已调整项目筛选，并新增数据统计、重复项提示、批量删除和快捷编辑。
- 优化部署上传确认与部署流程展示，集中呈现赛事、天气、Session 和规则信息，部署状态更加直观。
- 完善中英文界面文案、JSON 预览信息及响应式布局，并统一全局字号、字重和摘要卡片样式。

---

- Overhauled the event, server, assist rules, and preset management pages with configuration summaries, clearer status indicators, and improved empty states.
- Reworked event rules configuration with minute-based time inputs and automatic handling of dependent options for mandatory stops, refuelling, and driver counts.
- Enhanced BOP management with track, car class, keyword, and adjusted-entry filters, plus statistics, duplicate warnings, batch deletion, and streamlined editing.
- Improved deployment confirmation and workflow visibility by presenting event, weather, session, and rule details in a clearer structure.
- Expanded Chinese and English localization, enhanced JSON preview information and responsive layouts, and standardized typography and summary card styling.

### V2.0.3 - 2026/5/12
- 部署上传前二次确认弹窗增强。
- SSH已连接或连接时禁止切换已服务器保存，避免误操作。

---

- Enhanced secondary confirmation dialog for deployment uploads.
- Switching to a saved server profile is now disabled while an SSH connection is active or being established, to prevent accidental operations.


### V2.0.2 - 2026/5/5
- 新增卡片/表格双视图切换，支持展开车手列表与健康检查筛选，批量排查异常更高效。
- 新增 Entrylist JSON 导入（高级）与导出入口，CSV 导入失败提示与成功摘要（队伍数/警告数/异常数）更清晰。
- 密码输入框新增显示/隐藏按钮，表格列宽与溢出表现优化，整体交互更稳定。

---

- Added a toggle for switching between Card and Table views, now supporting the expansion of the driver list and health check filtering to facilitate more efficient batch troubleshooting of anomalies.
- Added options for importing (Advanced) and exporting Entrylist JSON files; failure notifications and success summaries (displaying team count, warnings, and anomalies) for CSV imports are now clearer.
- Added a show/hide button to password input fields; table column widths and overflow handling have been optimized, resulting in a more stable overall user experience.

### V2.0.1 - 2026/4/28
- 新增 Tauri 一键部署能力，部署更简单。
- 修复赛事配置页“添加 Session”按钮缺失问题。
- 修复滑块异常，交互更稳定。
- 优化 SSH 连接与保活，远程操作更顺畅。
- 支持从服务器读取赛事配置。

---

- Added one-click deployment capability for Tauri, making deployment simpler.
- Fixed an issue where the "Add Session" button was missing on the event configuration page.
- Fixed slider anomalies, resulting in more stable interactions.
- Optimized SSH connections and keep-alive mechanisms for smoother remote operations.
- Added support for reading event configurations directly from the server.

### V2.0.0 - 2026/4/21
- **UI 全面升级**：从 Web 网页重构为 Tauri 桌面应用。

---

- **Complete UI overhaul**: Refactoring a Web Application into a Tauri Desktop App

### V1.1.1 - 2026/4/6
- 项目展示名由 ACC Server Manager 更名为 **ACC Pitwall**（本地包名 `acc-pitwall`），因与其他项目重名。

---

- Renamed the product from **ACC Server Manager** to **ACC Pitwall** (local package name `acc-pitwall`) due to a naming conflict with another project.

### V1.1.0 - 2026/4/4
- 在上传配置前加入弹窗二确认配置信息

---

- Add a confirmation modal to verify configuration details before uploading.

### V1.0.1 - 2026/3/31
- 修复 BOP 车辆滑块数值不正确 

---

- Fixed incorrect slider values ​​for BOP vehicles.

---

<div align="center">
Made with ❤️ for the ACC Community | [GitHub](https://github.com/hwangzhun/ACC-Pit-Wall)
</div>
