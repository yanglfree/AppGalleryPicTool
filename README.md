# AppGalleryPicTool — 应用商店截图处理工具

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg)]()
[![Built with Tauri](https://img.shields.io/badge/Built%20with-Tauri%20v2-orange.svg)](https://tauri.app)

> 一站式批量处理手机 / 平板截图，使其符合各大应用商店上传规范。

![AppGalleryPicTool Screenshot](docs/screenshot.png)

---

## ✨ 功能特性

- **多平台预设** — 内置 HarmonyOS AppGallery、Apple App Store (iPhone / iPad) 三套规格预设，一键切换
- **智能裁剪** — 支持居中裁剪、顶部裁剪、适应填充三种模式
- **批量处理** — 拖拽或选择多张图片，一次性处理
- **格式转换** — 输出 PNG、JPG、WEBP，自动压缩至限制大小 (PNG/JPG ≤ 5MB, WEBP ≤ 200KB)
- **自定义尺寸** — 可自由设置输出宽高
- **快捷下载** — 单张保存或 ZIP 批量打包，保存后一键在 Finder 中查看
- **可配置下载路径** — 默认使用系统下载文件夹，支持自定义
- **原生体验** — 基于 Tauri v2 构建，轻量级原生桌面应用

## 📐 支持的平台规格

| 平台 | 尺寸 | 数量要求 |
|---|---|---|
| **HarmonyOS** | 1080 × 1920 (9:16) | 3 ~ 5 张 |
| **iPhone 6.5"** | 1242 × 2688 / 2688 × 1242 | 最多 10 张 |
| **iPhone 6.7"** | 1284 × 2778 / 2778 × 1284 | 最多 10 张 |
| **iPad 12.9"** | 2048 × 2732 / 2732 × 2048 | 最多 10 张 |
| **iPad 13"** | 2064 × 2752 / 2752 × 2064 | 最多 10 张 |

## 🚀 快速开始

### 使用预编译包

前往 [Releases](https://github.com/user/AppGalleryPicTool/releases) 下载对应平台的安装包：

- **macOS**: `AppGalleryPicTool_x.x.x_aarch64.dmg`
- **Windows**: `AppGalleryPicTool_x.x.x_x64-setup.exe` *(需自行构建)*
- **Linux**: `AppGalleryPicTool_x.x.x_amd64.AppImage` *(需自行构建)*

### 从源码构建

#### 前置要求

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://www.rust-lang.org/tools/install) >= 1.77
- [Tauri v2 系统依赖](https://v2.tauri.app/start/prerequisites/)

#### 步骤

```bash
# 克隆仓库
git clone https://github.com/user/AppGalleryPicTool.git
cd AppGalleryPicTool

# 安装前端依赖
npm install

# 开发模式 (热重载)
npm run tauri:dev

# 构建生产版本
npm run tauri:build
```

构建产物位于 `src-tauri/target/release/bundle/` 目录。

## 📖 使用说明

1. **选择平台** — 顶部切换 HarmonyOS / iPhone / iPad
2. **调整设置** — 选择输出格式、尺寸预设、裁剪模式
3. **添加图片** — 拖放或点击上传区域选择截图
4. **处理** — 点击「开始处理」按钮
5. **下载** — 单张保存或「下载全部 (ZIP)」批量打包

## 🏗️ 技术架构

```
AppGalleryPicTool/
├── src/                    # 前端
│   ├── index.html          # 单页面应用 (HTML + CSS + JS)
│   └── jszip.min.js        # JSZip 库 (离线打包用，当前未使用)
├── src-tauri/              # Rust 后端
│   ├── src/lib.rs          # Tauri 命令 (文件保存、目录操作)
│   ├── Cargo.toml          # Rust 依赖
│   ├── tauri.conf.json     # Tauri 配置
│   └── capabilities/       # 权限声明
├── package.json            # Node.js 配置
└── docs/                   # 文档
```

### 核心技术栈

| 层 | 技术 |
|---|---|
| 前端 | HTML5 Canvas + Vanilla JS |
| 后端 | Rust + Tauri v2 |
| 文件操作 | `std::fs` + `zip` crate |
| 原生对话框 | `tauri-plugin-dialog` |

### Tauri 命令

| 命令 | 功能 |
|---|---|
| `get_downloads_dir` | 获取系统默认下载目录 |
| `open_directory` | 在系统文件管理器中打开目录 |
| `save_file_to_dir` | 保存单个文件到指定目录 |
| `save_zip_to_dir` | 打包多个文件为 ZIP 并保存 |
| `pick_directory` | 弹出原生目录选择对话框 |

## 🔒 安全说明

- **无网络请求** — 所有图片处理在本地完成，不会上传任何数据
- **无密钥/凭据** — 代码中不包含任何 API Key、Secret 或 Token
- **最小权限** — Tauri 能力声明仅包含 `core:default` 和 `dialog` 权限
- **离线可用** — 无外部 CDN 依赖，完全离线运行

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

1. Fork 本仓库
2. 创建特性分支 (`git checkout -b feature/your-feature`)
3. 提交更改 (`git commit -m 'Add some feature'`)
4. 推送到分支 (`git push origin feature/your-feature`)
5. 提交 Pull Request

## 📝 许可证

本项目基于 [MIT License](LICENSE) 开源。
