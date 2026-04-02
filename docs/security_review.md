# 安全审查报告

## 审查日期：2026-04-02

## 审查结论：✅ 无安全问题

### 1. 密钥/凭据扫描

对项目所有源文件进行了关键词扫描，包括但不限于：
- `key`, `secret`, `token`, `password`, `api_key`, `apikey`, `private`

**结果**：未发现任何硬编码密钥、凭据或敏感信息。

### 2. 网络安全

- **无外部网络请求**：所有图片处理在本地 `<canvas>` 中完成
- **无 CDN 依赖**：所有资源（包括 JSZip 库）均本地打包
- **CSP 策略**：已配置严格的 Content Security Policy
  - `default-src 'self'` — 默认只加载本地资源
  - `script-src 'self' 'unsafe-inline'` — 仅允许本地和内联脚本
  - `img-src 'self' blob: data:` — 允许 blob/data URL（canvas 生成所需）
  - `connect-src ipc: http://ipc.localhost` — 仅允许 Tauri IPC 通信

### 3. 文件系统安全

- `open_directory` 命令在执行前验证目录是否存在
- `save_file_to_dir` / `save_zip_to_dir` 使用 `create_dir_all` 安全创建目录
- 文件名来自用户输入（原始文件名 + `_processed` 后缀），不含路径穿越风险
- Tauri 能力声明 (`capabilities/default.json`) 仅包含最小权限：
  - `core:default` — 基础功能
  - `dialog:default`, `dialog:allow-save`, `dialog:allow-open` — 原生对话框

### 4. 依赖安全

所有 Rust 依赖均为知名维护良好的 crate：
- `tauri` v2 — 官方框架
- `tauri-plugin-dialog` v2 — 官方对话框插件
- `zip` v2 — 成熟的 ZIP 处理库
- `dirs` v6 — 系统目录获取
- `filetime` v0.2 — 文件时间修改
- `time` v0.3 — 时间处理

### 5. 其他注意事项

- `start.sh` 是旧版 HTTP 服务器启动脚本，Tauri 版本不再需要，保留作为备用参考
- `src/jszip.min.js` 是离线打包的 JSZip 库，Tauri 版本中未在前端使用（ZIP 在 Rust 侧生成）
