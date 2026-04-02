# 开发指南

## 环境准备

### macOS

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 Node.js (推荐使用 nvm)
brew install nvm
nvm install 18

# Tauri 系统依赖 (macOS 自带 WebKit，无需额外安装)
```

### Windows

```bash
# 安装 Rust (https://www.rust-lang.org/tools/install)
# 安装 Node.js (https://nodejs.org/)
# 安装 WebView2 (Windows 10/11 通常已预装)
# 安装 Visual Studio Build Tools
```

### Linux

```bash
# Ubuntu/Debian
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libssl-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev

# 安装 Rust 和 Node.js 同 macOS
```

## 项目结构

```
AppGalleryPicTool/
├── src/index.html          # 前端单页面应用
├── src-tauri/
│   ├── src/lib.rs          # Rust 后端命令
│   ├── Cargo.toml          # Rust 依赖声明
│   ├── tauri.conf.json     # Tauri 应用配置
│   └── capabilities/       # 权限声明
├── package.json            # Node.js 项目配置
├── README.md               # 项目说明
├── LICENSE                 # MIT 许可证
└── CHANGELOG.md            # 变更日志
```

## 开发流程

```bash
# 安装依赖
npm install

# 启动开发模式 (带热重载)
npm run tauri:dev

# 构建生产版本
npm run tauri:build
```

### 构建产物

- **macOS**: `src-tauri/target/release/bundle/macos/AppGalleryPicTool.app`
- **macOS DMG**: `src-tauri/target/release/bundle/dmg/AppGalleryPicTool_x.x.x_aarch64.dmg`

## 添加新平台预设

1. 在 `src/index.html` 的 `PLATFORM_CONFIGS` 对象中添加新配置
2. 在 HTML 中的 `.platform-selector` 添加新按钮
3. 如有尺寸预设，在 `#sizePreset` 下拉框中添加 `<option>`

示例配置：

```javascript
newPlatform: {
  name: '平台名称',
  rules: [
    { icon: '🖼️', text: '规则描述' },
  ],
  defaultWidth: 1080,
  defaultHeight: 1920,
  enforceRatio: true,       // 是否强制宽高比
  expectedRatio: 9 / 16,    // enforceRatio=true 时需要
  ratioLabel: '9:16',
  minCount: 1,
  maxCount: 10,
  showPreset: false,        // 是否显示尺寸预设下拉
  presets: { ... },         // showPreset=true 时需要
},
```

## Tauri 命令开发

在 `src-tauri/src/lib.rs` 中添加新命令：

```rust
#[tauri::command]
async fn my_command(arg: String) -> Result<String, String> {
    // 实现逻辑
    Ok("result".to_string())
}
```

注册命令：

```rust
.invoke_handler(tauri::generate_handler![
    // ... 现有命令
    my_command
])
```

前端调用：

```javascript
const result = await invoke('my_command', { arg: 'value' });
```
