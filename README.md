# Nitro Video Downloader (Rust + Tauri)

A modern desktop video downloader built with **Tauri (Rust backend + HTML/CSS frontend)**.

## Features

- Modern desktop UI
- Download progress bar and status updates
- Auto cookie strategy for Bilibili:
  - `auto` tries browser cookie mode first
  - automatically falls back to `none` if browser cookie DB is locked
- Optional `cookies.txt` mode
- Auto-open output folder toggle after success
- Download history list (local, clickable)
- Hidden background download process window on Windows

## Tech Stack

- **Backend:** Rust + Tauri v2
- **Frontend:** Vanilla HTML/CSS/JS
- **Downloader engine:** `yt-dlp`
- **Muxing/merge:** `ffmpeg`

## Project Structure

- `src-tauri/` — Rust/Tauri backend
- `ui/` — frontend files
- `package.json` — Tauri CLI script

## Development

```powershell
npm install
npm run tauri dev
```

## Build (Windows)

```powershell
npm run tauri build
```

Installer output is typically under:

- `src-tauri\target\release\bundle\nsis\`

## Notes

- Ensure `yt-dlp.exe` and `ffmpeg.exe` are available as configured in Tauri resources.
- If premium formats require auth, use `cookies.txt` mode.

## License

Private/internal use unless you add a license.
