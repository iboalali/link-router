use crate::config::load_config;
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DESKTOP_FILE_NAME: &str = "link-router.desktop";
/// GNOME matches a window to its dock icon by the desktop file named after the window's
/// application ID, so each GTK application ID needs a desktop file of its own.
pub const MANAGER_DESKTOP_FILE_NAME: &str = "com.iboalali.LinkRouter.Manager.desktop";
pub const CHOOSER_DESKTOP_FILE_NAME: &str = "com.iboalali.LinkRouter.Chooser.desktop";
pub const ICON_NAME: &str = "link-router";
pub const NATIVE_HOST_NAME: &str = "com.iboalali.link_router";
const ICON_SVG: &str = include_str!("../assets/link-router.svg");

#[derive(Debug, Clone, Default)]
pub struct InstallOptions {
    pub register_default: bool,
    pub extension_ids: Vec<String>,
    pub binary_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallStatus {
    pub desktop_file: PathBuf,
    pub desktop_installed: bool,
    pub http_default: Option<String>,
    pub https_default: Option<String>,
    pub is_default_browser: bool,
    pub native_host_file: PathBuf,
    pub native_host_installed: bool,
}

pub fn desktop_file_path() -> PathBuf {
    desktop_entry_path(DESKTOP_FILE_NAME)
}

fn desktop_entry_path(file_name: &str) -> PathBuf {
    data_home().join("applications").join(file_name)
}

fn write_desktop_entry(file_name: &str, content: &str) -> Result<PathBuf, String> {
    let path = desktop_entry_path(file_name);
    fs::write(&path, content).map_err(|e| format!("failed to write {}: {}", path.display(), e))?;
    Ok(path)
}

pub fn icon_file_path() -> PathBuf {
    data_home()
        .join("icons/hicolor/scalable/apps")
        .join(format!("{}.svg", ICON_NAME))
}

fn data_home() -> PathBuf {
    if let Ok(xdg_data) = std::env::var("XDG_DATA_HOME") {
        if !xdg_data.trim().is_empty() {
            return PathBuf::from(xdg_data);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local/share")
}

/// The `target/` directory is disposable build output, so desktop and native-host entries
/// point at a copy here instead.
pub fn installed_binary_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local/bin/link-router")
}

pub fn native_host_manifest_path() -> PathBuf {
    if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg_config.trim().is_empty() {
            return PathBuf::from(xdg_config)
                .join("google-chrome/NativeMessagingHosts")
                .join(format!("{}.json", NATIVE_HOST_NAME));
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config/google-chrome/NativeMessagingHosts")
        .join(format!("{}.json", NATIVE_HOST_NAME))
}

pub fn install(opts: &InstallOptions) -> Result<Vec<String>, String> {
    let mut actions = Vec::new();
    let bin = match &opts.binary_path {
        Some(p) => p.clone(),
        None => {
            let current = std::env::current_exe()
                .map_err(|e| format!("failed to locate current binary: {}", e))?;
            let installed = installed_binary_path();
            if copy_binary(&current, &installed)? {
                actions.push(format!(
                    "Copied {} to {}",
                    current.display(),
                    installed.display()
                ));
            }
            installed
        }
    };
    let bin_str = bin.to_string_lossy();

    let icon_path = icon_file_path();
    if let Some(parent) = icon_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {}", parent.display(), e))?;
    }
    fs::write(&icon_path, ICON_SVG)
        .map_err(|e| format!("failed to write {}: {}", icon_path.display(), e))?;
    actions.push(format!("Wrote {}", icon_path.display()));
    let hicolor_dir = data_home().join("icons/hicolor");
    let _ = Command::new("gtk-update-icon-cache")
        .args(["-f", "-t"])
        .arg(&hicolor_dir)
        .status();

    let desktop_path = desktop_file_path();
    if let Some(parent) = desktop_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {}", parent.display(), e))?;
    }
    let exec_bin = if bin_str.contains(' ') {
        format!("\"{}\"", bin_str)
    } else {
        bin_str.to_string()
    };
    let handler_entry = format!(
        "[Desktop Entry]\n\
         Version=1.0\n\
         Type=Application\n\
         Name=Link Router\n\
         Comment=Route HTTP and HTTPS links to apps and browser profiles\n\
         Exec={} open %u\n\
         Icon={}\n\
         Terminal=false\n\
         NoDisplay=true\n\
         Categories=Network;WebBrowser;\n\
         MimeType=x-scheme-handler/http;x-scheme-handler/https;\n\
         StartupNotify=true\n",
        exec_bin, ICON_NAME
    );
    let manager_entry = format!(
        "[Desktop Entry]\n\
         Version=1.0\n\
         Type=Application\n\
         Name=Link Router\n\
         Comment=Manage link routing rules and browser profiles\n\
         Exec={} manager\n\
         Icon={}\n\
         Terminal=false\n\
         Categories=Settings;\n\
         StartupNotify=true\n",
        exec_bin, ICON_NAME
    );
    let chooser_entry = format!(
        "[Desktop Entry]\n\
         Version=1.0\n\
         Type=Application\n\
         Name=Link Router\n\
         Comment=Choose where to open a link\n\
         Exec={} open --ask %u\n\
         Icon={}\n\
         Terminal=false\n\
         NoDisplay=true\n",
        exec_bin, ICON_NAME
    );
    for (file_name, content) in [
        (DESKTOP_FILE_NAME, &handler_entry),
        (MANAGER_DESKTOP_FILE_NAME, &manager_entry),
        (CHOOSER_DESKTOP_FILE_NAME, &chooser_entry),
    ] {
        let path = write_desktop_entry(file_name, content)?;
        actions.push(format!("Wrote {}", path.display()));
    }

    if let Some(apps_dir) = desktop_path.parent() {
        let _ = Command::new("update-desktop-database")
            .arg(apps_dir)
            .status();
    }

    if opts.register_default {
        run_xdg_mime_default(DESKTOP_FILE_NAME)?;
        actions.push("Registered link-router.desktop for http and https".to_string());
    }

    let host_path = native_host_manifest_path();
    if opts.extension_ids.is_empty() && host_path.exists() {
        let wrapper_path = write_native_host_wrapper(&bin)?;
        actions.push(format!("Wrote {}", wrapper_path.display()));
    }

    if !opts.extension_ids.is_empty() {
        if let Some(parent) = host_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {}", parent.display(), e))?;
        }
        let wrapper_path = write_native_host_wrapper(&bin)?;
        // Each Chrome profile can give the unpacked extension its own ID, so IDs
        // registered by earlier installs stay allowed.
        let mut origins = existing_allowed_origins(&host_path);
        for id in &opts.extension_ids {
            let origin = format!("chrome-extension://{}/", id.trim());
            if !origins.contains(&origin) {
                origins.push(origin);
            }
        }
        let manifest = json!({
            "name": NATIVE_HOST_NAME,
            "description": "Link Router Chrome Native Messaging host",
            "path": wrapper_path.to_string_lossy(),
            "type": "stdio",
            "allowed_origins": origins
        });
        let rendered = serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("failed to serialize native host manifest: {}", e))?;
        fs::write(&host_path, rendered)
            .map_err(|e| format!("failed to write {}: {}", host_path.display(), e))?;
        actions.push(format!(
            "Wrote {} (allowed origins: {})",
            host_path.display(),
            origins.join(", ")
        ));
    }

    Ok(actions)
}

/// Returns false when `from` already is `to`. The copy goes through a temporary file and a
/// rename, so a running `link-router` at `to` never sees a half-written binary.
fn copy_binary(from: &Path, to: &Path) -> Result<bool, String> {
    if fs::canonicalize(from).ok() == fs::canonicalize(to).ok() && to.exists() {
        return Ok(false);
    }
    let dir = to
        .parent()
        .ok_or_else(|| format!("{} has no parent directory", to.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("failed to create {}: {}", dir.display(), e))?;
    let tmp = dir.join(".link-router.tmp");
    fs::copy(from, &tmp).map_err(|e| {
        format!(
            "failed to copy {} to {}: {}",
            from.display(),
            tmp.display(),
            e
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("failed to chmod {}: {}", tmp.display(), e))?;
    }
    fs::rename(&tmp, to).map_err(|e| {
        format!(
            "failed to move {} to {}: {}",
            tmp.display(),
            to.display(),
            e
        )
    })?;
    Ok(true)
}

fn existing_allowed_origins(host_path: &Path) -> Vec<String> {
    fs::read_to_string(host_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|v| v.get("allowed_origins").and_then(|o| o.as_array()).cloned())
        .map(|arr| {
            arr.iter()
                .filter_map(|o| o.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn write_native_host_wrapper(bin: &Path) -> Result<PathBuf, String> {
    let dir = crate::config::config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create {}: {}", dir.display(), e))?;
    let wrapper = dir.join("native-host.sh");
    let script = format!(
        "#!/bin/sh\nexec \"{}\" native-host\n",
        bin.to_string_lossy()
    );
    fs::write(&wrapper, script)
        .map_err(|e| format!("failed to write {}: {}", wrapper.display(), e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("failed to chmod {}: {}", wrapper.display(), e))?;
    }
    Ok(wrapper)
}

pub fn uninstall() -> Result<Vec<String>, String> {
    let mut actions = Vec::new();
    let current = status();

    if current.is_default_browser {
        let fallback_desktop = load_config()
            .ok()
            .and_then(|c| {
                c.fallback_target
                    .strip_prefix("desktop:")
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| "google-chrome.desktop".to_string());
        if fallback_desktop != DESKTOP_FILE_NAME {
            let _ = run_xdg_mime_default(&fallback_desktop);
            actions.push(format!(
                "Restored default http/https handler to {}",
                fallback_desktop
            ));
        }
    }

    let mut removed_desktop_entry = false;
    for file_name in [
        DESKTOP_FILE_NAME,
        MANAGER_DESKTOP_FILE_NAME,
        CHOOSER_DESKTOP_FILE_NAME,
    ] {
        let path = desktop_entry_path(file_name);
        if path.exists() {
            fs::remove_file(&path)
                .map_err(|e| format!("failed to remove {}: {}", path.display(), e))?;
            actions.push(format!("Removed {}", path.display()));
            removed_desktop_entry = true;
        }
    }
    if removed_desktop_entry {
        if let Some(apps_dir) = desktop_file_path().parent() {
            let _ = Command::new("update-desktop-database")
                .arg(apps_dir)
                .status();
        }
    }

    let icon_path = icon_file_path();
    if icon_path.exists() {
        fs::remove_file(&icon_path)
            .map_err(|e| format!("failed to remove {}: {}", icon_path.display(), e))?;
        actions.push(format!("Removed {}", icon_path.display()));
    }

    let host_path = native_host_manifest_path();
    if host_path.exists() {
        fs::remove_file(&host_path)
            .map_err(|e| format!("failed to remove {}: {}", host_path.display(), e))?;
        actions.push(format!("Removed {}", host_path.display()));
    }

    let wrapper = crate::config::config_dir().join("native-host.sh");
    if wrapper.exists() {
        let _ = fs::remove_file(&wrapper);
    }

    let installed = installed_binary_path();
    if installed.exists() {
        fs::remove_file(&installed)
            .map_err(|e| format!("failed to remove {}: {}", installed.display(), e))?;
        actions.push(format!("Removed {}", installed.display()));
    }

    Ok(actions)
}

pub fn status() -> InstallStatus {
    let desktop_file = desktop_file_path();
    let native_host_file = native_host_manifest_path();
    let http_default = query_xdg_mime("x-scheme-handler/http");
    let https_default = query_xdg_mime("x-scheme-handler/https");
    let is_default_browser = http_default.as_deref() == Some(DESKTOP_FILE_NAME)
        && https_default.as_deref() == Some(DESKTOP_FILE_NAME);

    InstallStatus {
        desktop_installed: desktop_file.exists(),
        desktop_file,
        http_default,
        https_default,
        is_default_browser,
        native_host_installed: native_host_file.exists(),
        native_host_file,
    }
}

fn run_xdg_mime_default(desktop_id: &str) -> Result<(), String> {
    if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg_config.trim().is_empty() {
            let _ = fs::create_dir_all(&xdg_config);
        }
    }
    for mime in ["x-scheme-handler/http", "x-scheme-handler/https"] {
        let status = Command::new("xdg-mime")
            .args(["default", desktop_id, mime])
            .status()
            .map_err(|e| format!("failed to execute xdg-mime: {}", e))?;
        if !status.success() {
            return Err(format!(
                "xdg-mime exited with status {} for {}",
                status, mime
            ));
        }
    }
    Ok(())
}

fn query_xdg_mime(mime: &str) -> Option<String> {
    let out = Command::new("xdg-mime")
        .args(["query", "default", mime])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if val.is_empty() {
        None
    } else {
        Some(val)
    }
}
