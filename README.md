# Nitro Video Downloader (Rust + Tauri)

中文 | [English](#english)

---

## 中文

一个现代化桌面视频下载器，基于 **Tauri（Rust 后端 + HTML/CSS 前端）** 构建。

### 功能特性

- 现代化桌面界面
- 下载进度条与状态提示
- Bilibili 自动 Cookie 策略：
  - `auto` 模式优先尝试浏览器 Cookie
  - 若浏览器 Cookie 数据库被占用，会自动回退到 `none`
- 支持 `cookies.txt` 模式
- 支持下载完成后自动打开输出目录
- 本地下载历史列表（可点击打开）
- Windows 下下载过程隐藏后台控制台窗口

### 技术栈

- **后端：** Rust + Tauri v2
- **前端：** Vanilla HTML/CSS/JS
- **下载引擎：** `yt-dlp`
- **音视频合并：** `ffmpeg`

### 项目结构

- `src-tauri/`：Rust / Tauri 后端
- `ui/`：前端页面资源
- `package.json`：Tauri CLI 脚本

### 本地开发

```powershell
npm install
npm run tauri dev
```

### 构建（Windows）

```powershell
npm run tauri build
```

安装包通常输出在：

- `src-tauri\target\release\bundle\nsis\`

### 说明

- 请确保 `yt-dlp.exe` 与 `ffmpeg.exe` 按 Tauri resources 配置正确打包。
- 如需会员清晰度或登录态资源，建议使用 `cookies.txt` 模式。

### 许可证

- 本项目源码：MIT（见 `LICENSE`）
- 第三方依赖许可证说明：见 `THIRD_PARTY_NOTICES.md`

---

## English

A modern desktop video downloader built with **Tauri (Rust backend + HTML/CSS frontend)**.

### Features

- Modern desktop UI
- Download progress bar and status updates
- Auto cookie strategy for Bilibili:
  - `auto` tries browser cookie mode first
  - automatically falls back to `none` if browser cookie DB is locked
- Optional `cookies.txt` mode
- Auto-open output folder toggle after success
- Local download history list (clickable)
- Hidden background console window on Windows while downloading

### Tech Stack

- **Backend:** Rust + Tauri v2
- **Frontend:** Vanilla HTML/CSS/JS
- **Downloader engine:** `yt-dlp`
- **Muxing/merge:** `ffmpeg`

### Project Structure

- `src-tauri/` — Rust/Tauri backend
- `ui/` — frontend files
- `package.json` — Tauri CLI script

### Development

```powershell
npm install
npm run tauri dev
```

### Build (Windows)

```powershell
npm run tauri build
```

Installer output is typically under:

- `src-tauri\target\release\bundle\nsis\`

### Notes

- Ensure `yt-dlp.exe` and `ffmpeg.exe` are bundled as configured in Tauri resources.
- For premium/authenticated formats, prefer `cookies.txt` mode.

### License

- Project source code: MIT (see `LICENSE`)
- Third-party notices: see `THIRD_PARTY_NOTICES.md`
