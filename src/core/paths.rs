use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

const APP_DATA_DIR_NAME: &str = "donkey_kong_1981";

/// Returns the macOS `.app/Contents/Resources` directory when the executable is running
/// inside a bundled macOS application (`*.app/Contents/MacOS/<bin>`).
pub fn bundle_resources_dir_from_exe(exe_path: &Path) -> Option<PathBuf> {
    let exe_dir = exe_path.parent()?;
    if exe_dir.file_name() != Some(OsStr::new("MacOS")) {
        return None;
    }
    let contents_dir = exe_dir.parent()?;
    if contents_dir.file_name() != Some(OsStr::new("Contents")) {
        return None;
    }
    let app_dir = contents_dir.parent()?;
    if app_dir.extension() != Some(OsStr::new("app")) {
        return None;
    }
    Some(contents_dir.join("Resources"))
}

fn current_exe_dir_and_resources() -> (Option<PathBuf>, Option<PathBuf>) {
    let Ok(exe_path) = std::env::current_exe() else {
        return (None, None);
    };
    let exe_dir = exe_path.parent().map(Path::to_path_buf);
    let resources_dir = bundle_resources_dir_from_exe(&exe_path);
    (exe_dir, resources_dir)
}

fn user_app_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        return std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join(APP_DATA_DIR_NAME)
        });
    }
    #[cfg(target_os = "windows")]
    {
        return std::env::var_os("APPDATA")
            .map(|appdata| PathBuf::from(appdata).join(APP_DATA_DIR_NAME));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            return Some(PathBuf::from(xdg).join(APP_DATA_DIR_NAME));
        }
        return std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join(APP_DATA_DIR_NAME)
        });
    }
}

fn resolve_asset_with_roots(
    relative: &str,
    cwd: Option<&Path>,
    exe_dir: Option<&Path>,
    resources_dir: Option<&Path>,
) -> PathBuf {
    if let Some(cwd_dir) = cwd {
        let cwd_candidate = cwd_dir.join(relative);
        if cwd_candidate.exists() {
            return cwd_candidate;
        }
    }

    if let Some(dir) = exe_dir {
        let exe_candidate = dir.join(relative);
        if exe_candidate.exists() {
            return exe_candidate;
        }
    }

    if let Some(res) = resources_dir {
        let full_bundle = res.join(relative);
        if full_bundle.exists() {
            return full_bundle;
        }
        if let Some(stripped) = relative.strip_prefix("assets/") {
            let flat_bundle = res.join(stripped);
            if flat_bundle.exists() {
                return flat_bundle;
            }
        }
    }

    PathBuf::from(relative)
}

/// Resolves a read-only resource path (`assets/sprites/...`, `assets/sounds/...`, `assets/fonts/...`)
/// across the working directory, executable directory, and macOS `.app/Contents/Resources`.
pub fn resolve_asset_path(relative: &str) -> PathBuf {
    let (exe_dir, resources_dir) = current_exe_dir_and_resources();
    resolve_asset_with_roots(
        relative,
        Some(Path::new(".")),
        exe_dir.as_deref(),
        resources_dir.as_deref(),
    )
}

/// Resolves the optional `dk_config.ini` path, checking Application Support first when bundled.
pub fn resolve_config_path(relative: &str) -> PathBuf {
    let (exe_dir, resources_dir) = current_exe_dir_and_resources();
    if resources_dir.is_some() {
        if let Some(app_dir) = user_app_data_dir() {
            let filename = Path::new(relative)
                .file_name()
                .unwrap_or_else(|| OsStr::new("dk_config.ini"));
            let user_cfg = app_dir.join(filename);
            if user_cfg.exists() {
                return user_cfg;
            }
        }
    }
    resolve_asset_with_roots(
        relative,
        Some(Path::new(".")),
        exe_dir.as_deref(),
        resources_dir.as_deref(),
    )
}

/// Resolves a writable `hiscores.ini` location (`~/Library/Application Support/donkey_kong_1981/`
/// when running inside a `.app` bundle, or `assets/hiscores.ini` otherwise).
pub fn resolve_hiscore_path(relative: &str) -> PathBuf {
    let (exe_dir, resources_dir) = current_exe_dir_and_resources();
    if let Some(res) = resources_dir.as_deref() {
        if let Some(app_dir) = user_app_data_dir() {
            let filename = Path::new(relative)
                .file_name()
                .unwrap_or_else(|| OsStr::new("hiscores.ini"));
            let writable = app_dir.join(filename);
            if !writable.exists() {
                let bundled = resolve_asset_with_roots(
                    relative,
                    Some(Path::new(".")),
                    exe_dir.as_deref(),
                    Some(res),
                );
                if bundled.exists() {
                    if let Ok(()) = fs::create_dir_all(&app_dir) {
                        let _ = fs::copy(&bundled, &writable);
                    }
                }
            }
            return writable;
        }
    }

    let cwd_path = PathBuf::from(relative);
    if cwd_path.exists() || Path::new("assets").is_dir() {
        return cwd_path;
    }

    if let Some(dir) = exe_dir.as_deref() {
        if dir.join("assets").is_dir() {
            return dir.join(relative);
        }
    }

    cwd_path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_resources_dir_detects_macos_app_executable_layout() {
        let exe = Path::new("/Applications/Donkey Kong.app/Contents/MacOS/donkey_kong_1981");
        assert_eq!(
            bundle_resources_dir_from_exe(exe),
            Some(PathBuf::from("/Applications/Donkey Kong.app/Contents/Resources"))
        );
        assert_eq!(
            bundle_resources_dir_from_exe(Path::new("/repo/target/release/donkey_kong_1981")),
            None
        );
    }

    #[test]
    fn resolve_asset_with_roots_finds_bundled_resources_in_both_layouts() {
        let tmp = std::env::temp_dir().join("dk_paths_unit_test");
        let _ = fs::remove_dir_all(&tmp);
        let empty_cwd = tmp.join("empty_cwd");
        fs::create_dir_all(&empty_cwd).unwrap();

        let res_nested = tmp.join("nested_res");
        fs::create_dir_all(res_nested.join("assets/sprites")).unwrap();
        fs::write(res_nested.join("assets/sprites/jump_man.png"), b"png").unwrap();

        let found_nested = resolve_asset_with_roots(
            "assets/sprites/jump_man.png",
            Some(&empty_cwd),
            None,
            Some(&res_nested),
        );
        assert_eq!(found_nested, res_nested.join("assets/sprites/jump_man.png"));

        let res_flat = tmp.join("flat_res");
        fs::create_dir_all(res_flat.join("sounds")).unwrap();
        fs::write(res_flat.join("sounds/jump.wav"), b"wav").unwrap();

        let found_flat = resolve_asset_with_roots(
            "assets/sounds/jump.wav",
            Some(&empty_cwd),
            None,
            Some(&res_flat),
        );
        assert_eq!(found_flat, res_flat.join("sounds/jump.wav"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
