use std::sync::Mutex;
use std::time::Instant;

use mod_api::{
    self, ClientHost, Hooks, PlayerLoggedInEvent, RenderGuiPostEvent, ServerHost, Text,
};

#[derive(Default)]
struct Mod {
    fps: Mutex<Fps>,
}

#[derive(Default)]
struct Fps {
    start: Option<Instant>,
    frames: u32,
    shown: u32,
}

impl Fps {
    fn tick(&mut self) -> u32 {
        let now = Instant::now();
        let Some(start) = self.start else {
            self.start = Some(now);
            return 0;
        };
        self.frames += 1;
        let seconds = now.duration_since(start).as_secs_f32();
        if seconds >= 0.5 {
            self.shown = (self.frames as f32 / seconds).round() as u32;
            self.frames = 0;
            self.start = Some(now);
        }
        self.shown
    }
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(brineland_welcome(event.name)));
        }
    }

    fn render_gui_post(&self, _host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let Ok(mut fps) = self.fps.lock() else { return };
        let label = format!("BRINELAND | {} FPS", fps.tick());
        event.draw.text_scaled(&label, [4.0, 4.0], 1.0, 0xFFF4F4F6, true);
    }
}

fn brineland_welcome(player: &str) -> String {
    format!("§0[§8§lBRINELAND§0] §8» §7Welcome back, §f{player}§7! §8Play in the dark.")
}
