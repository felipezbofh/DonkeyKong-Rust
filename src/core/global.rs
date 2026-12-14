#[derive(Debug, Clone)]
pub struct GlobalSettings {
    pub window_width_px: i32,
    pub window_height_px: i32,
    pub is_debug_draw: bool,
    pub is_debug_enabled: bool,
    pub is_jm_invulnerable: bool,
    pub is_classic_mode: bool,
}

impl Default for GlobalSettings {
    fn default() -> Self {
        Self {
            window_width_px: 672,
            window_height_px: 768,
            is_debug_draw: false,
            is_debug_enabled: false,
            is_jm_invulnerable: false,
            is_classic_mode: true,
        }
    }
}
