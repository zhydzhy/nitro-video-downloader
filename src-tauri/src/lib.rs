use regex::Regex;
use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Serialize, Clone)]
struct ProgressEvent {
  status: String,
  message: String,
  percent: f32,
}

#[derive(serde::Deserialize, Clone)]
struct DownloadRequest {
  url: String,
  cookie_mode: String,
  cookie_file: Option<String>,
  output_dir: String,
}

#[derive(Default)]
struct RunOutcome {
  ok: bool,
  cookie_lock: bool,
  error: String,
}

fn resolve_bin(app: &AppHandle, resource_dir: &Path, name: &str) -> Option<PathBuf> {
  let mut candidates: Vec<PathBuf> = vec![
    resource_dir.join(name),
    resource_dir.join("resources").join(name),
    PathBuf::from(name),
  ];

  if let Ok(exe) = std::env::current_exe() {
    if let Some(parent) = exe.parent() {
      candidates.push(parent.join(name));
      candidates.push(parent.join("resources").join(name));
      candidates.push(parent.join("_up_").join(name));
      candidates.push(parent.join("_up_").join("resources").join(name));
    }
  }

  if let Ok(home) = std::env::var("USERPROFILE") {
    let dev = PathBuf::from(home)
      .join("Documents")
      .join("Personal Projects")
      .join("video-downloader");
    candidates.push(dev.join(name));
    if name.eq_ignore_ascii_case("yt-dlp.exe") {
      candidates.push(dev.join("Scripts").join("yt-dlp.exe"));
    }
  }

  for c in candidates {
    if c.exists() {
      return Some(c);
    }
  }

  let _ = app.emit(
    "download-finish",
    ProgressEvent {
      status: "error".into(),
      message: format!("缺少依赖文件: {name}"),
      percent: 0.0,
    },
  );
  None
}

fn run_once(app: &AppHandle, req: &DownloadRequest, cookie_mode: &str) -> RunOutcome {
  let resource_dir: PathBuf = match app.path().resource_dir() {
    Ok(d) => d,
    Err(e) => {
      return RunOutcome {
        ok: false,
        cookie_lock: false,
        error: e.to_string(),
      }
    }
  };

  let ytdlp = match resolve_bin(app, &resource_dir, "yt-dlp.exe") {
    Some(p) => p,
    None => {
      return RunOutcome {
        ok: false,
        cookie_lock: false,
        error: "yt-dlp.exe not found".into(),
      }
    }
  };

  let ffmpeg = resolve_bin(app, &resource_dir, "ffmpeg.exe");

  let mut cmd = Command::new(ytdlp);
  cmd.arg(&req.url)
    .arg("-f")
    .arg("bestvideo+bestaudio/best")
    .arg("--merge-output-format")
    .arg("mp4")
    .arg("--newline")
    .arg("--no-playlist")
    .arg("--windows-filenames")
    .arg("--encoding")
    .arg("utf-8")
    .arg("--retries")
    .arg("5")
    .arg("--fragment-retries")
    .arg("5")
    .arg("--socket-timeout")
    .arg("20")
    .arg("--force-ipv4")
    .arg("-o")
    .arg(format!("{}\\%(title)s.%(ext)s", req.output_dir));

  if let Some(ff) = ffmpeg {
    cmd.arg("--ffmpeg-location").arg(ff);
  }

  match cookie_mode {
    "chrome" => {
      cmd.arg("--cookies-from-browser").arg("chrome");
    }
    "edge" => {
      cmd.arg("--cookies-from-browser").arg("edge");
    }
    "cookies.txt" => {
      if let Some(cf) = &req.cookie_file {
        cmd.arg("--cookies").arg(cf);
      }
    }
    _ => {}
  }

  #[cfg(target_os = "windows")]
  {
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    cmd.creation_flags(CREATE_NO_WINDOW);
  }

  cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
  let mut child = match cmd.spawn() {
    Ok(c) => c,
    Err(e) => {
      return RunOutcome {
        ok: false,
        cookie_lock: false,
        error: format!("Failed to start yt-dlp: {e}"),
      }
    }
  };

  let stdout = match child.stdout.take() {
    Some(s) => s,
    None => {
      return RunOutcome {
        ok: false,
        cookie_lock: false,
        error: "No stdout".into(),
      }
    }
  };
  let stderr = match child.stderr.take() {
    Some(s) => s,
    None => {
      return RunOutcome {
        ok: false,
        cookie_lock: false,
        error: "No stderr".into(),
      }
    }
  };

  let cookie_lock = Arc::new(Mutex::new(false));
  let err_text = Arc::new(Mutex::new(String::new()));

  let app1 = app.clone();
  let t_out = std::thread::spawn(move || {
    let re = Regex::new(r"(?P<p>[0-9]+(?:\.[0-9]+)?)%").unwrap();
    let reader = BufReader::new(stdout);
    for line in reader.lines().map_while(Result::ok) {
      let percent = re
        .captures(&line)
        .and_then(|c| c.name("p"))
        .and_then(|m| m.as_str().parse::<f32>().ok())
        .unwrap_or(0.0);

      let msg = if line.contains("Merging formats") {
        "正在合并音视频...".to_string()
      } else if percent > 0.0 {
        format!("下载中 {percent:.1}%")
      } else {
        "正在处理...".to_string()
      };

      let _ = app1.emit(
        "download-progress",
        ProgressEvent {
          status: "progress".into(),
          message: msg,
          percent,
        },
      );
    }
  });

  let lock2 = cookie_lock.clone();
  let err2 = err_text.clone();
  let t_err = std::thread::spawn(move || {
    let reader = BufReader::new(stderr);
    for line in reader.lines().map_while(Result::ok) {
      if line.contains("Could not copy Chrome cookie database")
        || line.contains("Could not copy Edge cookie database")
      {
        if let Ok(mut b) = lock2.lock() {
          *b = true;
        }
      }
      if line.contains("ERROR:") {
        if let Ok(mut s) = err2.lock() {
          if s.is_empty() {
            *s = line;
          }
        }
      }
    }
  });

  let status = child.wait();
  let _ = t_out.join();
  let _ = t_err.join();

  let lock = cookie_lock.lock().map(|v| *v).unwrap_or(false);
  let err = err_text.lock().map(|v| v.clone()).unwrap_or_default();

  match status {
    Ok(s) if s.success() => RunOutcome {
      ok: true,
      cookie_lock: false,
      error: String::new(),
    },
    Ok(_) => RunOutcome {
      ok: false,
      cookie_lock: lock,
      error: if err.is_empty() {
        "下载失败，请重试".into()
      } else {
        err
      },
    },
    Err(e) => RunOutcome {
      ok: false,
      cookie_lock: lock,
      error: e.to_string(),
    },
  }
}

#[tauri::command]
fn start_download(app: AppHandle, req: DownloadRequest) -> Result<(), String> {
  if req.url.trim().is_empty() {
    return Err("URL is empty".into());
  }

  let mode = if req.cookie_mode == "auto" {
    if req.url.contains("bilibili.com") {
      "chrome".to_string()
    } else {
      "none".to_string()
    }
  } else {
    req.cookie_mode.clone()
  };

  let first = run_once(&app, &req, &mode);

  if first.ok {
    let _ = app.emit(
      "download-finish",
      ProgressEvent {
        status: "ok".into(),
        message: "下载完成".into(),
        percent: 100.0,
      },
    );
    return Ok(());
  }

  if first.cookie_lock && (mode == "chrome" || mode == "edge") {
    let _ = app.emit(
      "download-progress",
      ProgressEvent {
        status: "progress".into(),
        message: "浏览器 Cookie 被占用，自动切换无 Cookie 重试...".into(),
        percent: 0.0,
      },
    );

    let second = run_once(&app, &req, "none");
    if second.ok {
      let _ = app.emit(
        "download-finish",
        ProgressEvent {
          status: "ok".into(),
          message: "下载完成".into(),
          percent: 100.0,
        },
      );
      return Ok(());
    }

    return Err(second.error);
  }

  Err(first.error)
}



#[tauri::command]
fn latest_media_file(dir: String) -> Result<String, String> {
  let p = PathBuf::from(dir);
  if !p.exists() {
    return Err("目录不存在".into());
  }

  let mut latest: Option<(std::time::SystemTime, PathBuf)> = None;
  let exts = ["mp4", "mkv", "webm", "mov", "flv", "mp3", "m4a", "wav"];

  for e in std::fs::read_dir(&p).map_err(|e| e.to_string())? {
    let e = e.map_err(|e| e.to_string())?;
    let path = e.path();
    if !path.is_file() {
      continue;
    }
    let ok_ext = path
      .extension()
      .and_then(|x| x.to_str())
      .map(|x| exts.iter().any(|v| v.eq_ignore_ascii_case(x)))
      .unwrap_or(false);
    if !ok_ext {
      continue;
    }

    let m = e
      .metadata()
      .map_err(|e| e.to_string())?
      .modified()
      .map_err(|e| e.to_string())?;

    match &latest {
      Some((lm, _)) if &m <= lm => {}
      _ => latest = Some((m, path)),
    }
  }

  latest
    .map(|(_, p)| p.to_string_lossy().to_string())
    .ok_or_else(|| "目录中未找到媒体文件".into())
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
  #[cfg(target_os = "windows")]
  {
    std::process::Command::new("explorer")
      .arg(path)
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[cfg(target_os = "macos")]
  {
    std::process::Command::new("open")
      .arg(path)
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[cfg(target_os = "linux")]
  {
    std::process::Command::new("xdg-open")
      .arg(path)
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[allow(unreachable_code)]
  Err("Unsupported platform".into())
}

#[tauri::command]
fn open_output_dir(path: String) -> Result<(), String> {
  #[cfg(target_os = "windows")]
  {
    std::process::Command::new("explorer")
      .arg(path)
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[cfg(target_os = "macos")]
  {
    std::process::Command::new("open")
      .arg(path)
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[cfg(target_os = "linux")]
  {
    std::process::Command::new("xdg-open")
      .arg(path)
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[allow(unreachable_code)]
  Err("Unsupported platform".into())
}

#[tauri::command]
fn app_dir(app: AppHandle) -> Result<String, String> {
  if let Ok(p) = app.path().download_dir() {
    return Ok(p.to_string_lossy().to_string());
  }
  if let Ok(p) = app.path().home_dir() {
    return Ok(p.to_string_lossy().to_string());
  }
  Err("无法获取默认目录".into())
}

pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![start_download, app_dir, open_output_dir, latest_media_file, open_path])
    .run(tauri::generate_context!())
    .expect("error while running tauri app");
}
