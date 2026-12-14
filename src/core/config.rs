use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::core::gamepad::ControllerProfile;
use crate::core::global::GlobalSettings;
use crate::core::input::{ControlScheme, ARROWS_CONTROL_SCHEME, WASD_CONTROL_SCHEME};
use crate::core::log::{log, LogLevel, FMT_BOLD, FMT_CLEAR};
use crate::game::constants::{WORLD_HEIGHT_PX, WORLD_WIDTH_PX};

/// Minimal Allegro-compatible INI reader/writer supporting global keys and `[section]` groups.
#[derive(Debug, Default, Clone)]
pub struct IniFile {
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

impl IniFile {
    pub fn load(path: impl AsRef<Path>) -> Option<Self> {
        let contents = fs::read_to_string(path).ok()?;
        Some(Self::parse(&contents))
    }

    pub fn parse(contents: &str) -> Self {
        let mut ini = Self::default();
        let mut current_section = String::new();
        for raw_line in contents.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].trim().to_string();
                ini.sections.entry(current_section.clone()).or_default();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim().to_string();
                let value = v.trim().to_string();
                ini.sections
                    .entry(current_section.clone())
                    .or_default()
                    .insert(key, value);
            }
        }
        ini
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections
            .get(section)
            .and_then(|s| s.get(key))
            .map(|s| s.as_str())
    }

    pub fn set(&mut self, section: &str, key: impl Into<String>, value: impl Into<String>) {
        self.sections
            .entry(section.to_string())
            .or_default()
            .insert(key.into(), value.into());
    }

    pub fn save(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut out = String::new();
        if let Some(global) = self.sections.get("") {
            for (k, v) in global {
                out.push_str(&format!("{k} = {v}\n"));
            }
        }
        for (sec, map) in &self.sections {
            if sec.is_empty() {
                continue;
            }
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&format!("[{sec}]\n"));
            for (k, v) in map {
                out.push_str(&format!("{k} = {v}\n"));
            }
        }
        fs::write(path, out)
    }
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub target_fps_hz: f32,
    pub is_fullscreen: bool,
    pub control_scheme: &'static ControlScheme,
    pub controller_profile: ControllerProfile,
    pub global: GlobalSettings,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            target_fps_hz: 60.0,
            is_fullscreen: false,
            control_scheme: &ARROWS_CONTROL_SCHEME,
            controller_profile: ControllerProfile::Auto,
            global: GlobalSettings::default(),
        }
    }
}

pub fn load_config(path: impl AsRef<Path>) -> AppConfig {
    log(LogLevel::Info, "loading config");
    let mut cfg = AppConfig::default();

    let Some(ini) = IniFile::load(path) else {
        log(LogLevel::Warning, "failed to load config file");
        return cfg;
    };

    let log_set_value = |name: &str, value: &str| {
        log(
            LogLevel::Info,
            &format!("set '{FMT_BOLD}{name}{FMT_CLEAR}' to '{FMT_BOLD}{value}{FMT_CLEAR}'."),
        );
    };
    let log_invalid_value = |name: &str, value: &str, reason: &str| {
        log(
            LogLevel::Warning,
            &format!(
                "invalid config value '{FMT_BOLD}{value}{FMT_CLEAR}' for config property '{FMT_BOLD}{name}{FMT_CLEAR}'; {reason}"
            ),
        );
    };

    if let Some(value) = ini.get("core", "target_fps_hz") {
        match value.parse::<f32>() {
            Ok(v) if v.is_finite() && v > 0.0 => {
                cfg.target_fps_hz = v;
                log_set_value("target_fps_hz", value);
            }
            _ => log_invalid_value("target_fps_hz", value, "expected positive double."),
        }
    }

    let mut is_valid_window_size = true;
    if let Some(value) = ini.get("core", "window_width_px") {
        match value.parse::<i32>() {
            Ok(v) => {
                cfg.global.window_width_px = v;
                log_set_value("window_width_px", value);
            }
            Err(_) => {
                log_invalid_value("window_width_px", value, "expected integer.");
                is_valid_window_size = false;
            }
        }
    }
    if let Some(value) = ini.get("core", "window_height_px") {
        match value.parse::<i32>() {
            Ok(v) => {
                cfg.global.window_height_px = v;
                log_set_value("window_height_px", value);
            }
            Err(_) => {
                log_invalid_value("window_height_px", value, "expected integer.");
                is_valid_window_size = false;
            }
        }
    }
    if cfg.global.window_width_px < WORLD_WIDTH_PX {
        log(
            LogLevel::Info,
            "config value for window width too small! ignoring...",
        );
        is_valid_window_size = false;
    }
    if cfg.global.window_height_px < WORLD_HEIGHT_PX {
        log(
            LogLevel::Info,
            "config value for window height too small! ignoring...",
        );
        is_valid_window_size = false;
    }
    if !is_valid_window_size {
        cfg.global.window_width_px = WORLD_WIDTH_PX;
        cfg.global.window_height_px = WORLD_HEIGHT_PX;
        log_set_value(
            "window_width_px",
            &cfg.global.window_width_px.to_string(),
        );
        log_set_value(
            "window_height_px",
            &cfg.global.window_height_px.to_string(),
        );
    }

    if let Some(value) = ini.get("core", "control_scheme") {
        match value {
            "wasd" => {
                cfg.control_scheme = &WASD_CONTROL_SCHEME;
                log_set_value("control_scheme", value);
            }
            "arrows" => {
                cfg.control_scheme = &ARROWS_CONTROL_SCHEME;
                log_set_value("control_scheme", value);
            }
            _ => log_invalid_value("control_scheme", value, "unknown option"),
        }
    }

    if let Some(value) = ini.get("core", "controller_profile") {
        if let Some(profile) = ControllerProfile::parse_config(value) {
            cfg.controller_profile = profile;
            log_set_value("controller_profile", profile.as_config_str());
        } else {
            log_invalid_value(
                "controller_profile",
                value,
                "expected auto, ps5, xbox, or generic.",
            );
        }
    }

    if let Some(value) = ini.get("core", "debug_mode") {
        match value.parse::<i32>() {
            Ok(v) => {
                let enabled = v > 0;
                log_set_value("debug_mode", if enabled { "true" } else { "false" });
                cfg.global.is_debug_enabled = enabled;
            }
            Err(_) => {
                log_invalid_value("debug_mode", value, "expected integer (boolean).");
                cfg.global.is_debug_enabled = false;
            }
        }
    }

    if let Some(value) = ini.get("core", "invulnerable_mode") {
        match value.parse::<i32>() {
            Ok(v) => {
                let enabled = v > 0;
                log_set_value(
                    "invulnerable_mode",
                    if enabled { "true" } else { "false" },
                );
                cfg.global.is_jm_invulnerable = enabled;
            }
            Err(_) => {
                log_invalid_value("invulnerable_mode", value, "expected integer (boolean).");
                cfg.global.is_jm_invulnerable = false;
            }
        }
    }

    if let Some(value) = ini.get("core", "classic_mode") {
        match value.parse::<i32>() {
            Ok(v) => {
                let enabled = v > 0;
                log_set_value("classic mode", if enabled { "true" } else { "false" });
                cfg.global.is_classic_mode = enabled;
            }
            Err(_) => {
                log_invalid_value("classic_mode", value, "expected integer (boolean).");
                cfg.global.is_classic_mode = true;
            }
        }
    }

    if let Some(value) = ini.get("core", "fullscreen") {
        match value.parse::<i32>() {
            Ok(v) => {
                cfg.is_fullscreen = v > 0;
                log_set_value(
                    "fullscreen mode",
                    if cfg.is_fullscreen { "true" } else { "false" },
                );
            }
            Err(_) => {
                log_invalid_value("fullscreen", value, "expected integer (boolean).");
                cfg.is_fullscreen = false;
            }
        }
    }

    cfg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ini_sections_and_global_keys() {
        let ini = IniFile::parse(
            "NAME0 = CAT\nSCORE0 = 500\n\n[core]\ntarget_fps_hz = 60\ncontrol_scheme = wasd\ncontroller_profile = ps5\n",
        );
        assert_eq!(ini.get("", "NAME0"), Some("CAT"));
        assert_eq!(ini.get("", "SCORE0"), Some("500"));
        assert_eq!(ini.get("core", "target_fps_hz"), Some("60"));
        assert_eq!(ini.get("core", "control_scheme"), Some("wasd"));
        assert_eq!(
            ControllerProfile::parse_config(ini.get("core", "controller_profile").unwrap()),
            Some(ControllerProfile::Ps5)
        );
    }
}
