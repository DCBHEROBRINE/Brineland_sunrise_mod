use mod_api::{self, Hooks};

#[derive(Debug)]
pub struct BrinelandTheme {
    pub panel_bg_argb: u32,
    pub card_bg_argb: u32,
    pub border_argb: u32,
    pub text_primary_argb: u32,
    pub text_muted_argb: u32,
}

impl Default for BrinelandTheme {
    fn default() -> Self {
        Self {
            // Deep obsidian black theme
            panel_bg_argb: 0xE6_0A0A0C,
            card_bg_argb: 0xCC_141418,
            border_argb: 0xFF_27272F,
            text_primary_argb: 0xFF_F4F4F6,
            text_muted_argb: 0xFF_9A9AA6,
        }
    }
}

#[derive(Debug)]
pub struct HudConfig {
    pub show_fps: bool,
    pub show_coords: bool,
    pub show_ping: bool,
}

impl Default for HudConfig {
    fn default() -> Self {
        Self {
            show_fps: true,
            show_coords: true,
            show_ping: true,
        }
    }
}

#[derive(Default)]
pub struct BrinelandMod {
    pub theme: BrinelandTheme,
    pub hud: HudConfig,
}

#[mod_api::sunrise_mod]
impl Hooks for BrinelandMod {
    // Implement client HUD & keybind hooks from Sunrise's `Hooks` trait here
}
