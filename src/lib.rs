use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mod_api::*;

const MOD_ID: &str = "brineland";
const UNBOUND: &str = "key.keyboard.unknown";

const KEY_MENU: &str = "open_menu";
const MODULES: [(&str, &str); 4] = [
    ("toggle_fps", "FPS"),
    ("toggle_coords", "Coordinates"),
    ("toggle_keystrokes", "Keystrokes"),
    ("toggle_cps", "CPS"),
];

const BG: u32 = 0xE60A0A0C;
const EDGE: u32 = 0xFF27272F;
const TEXT: u32 = 0xFFF4F4F6;
const MUTED: u32 = 0xFF9A9AA6;
const LIT: u32 = 0xFFF4F4F6;

#[derive(Default)]
struct Mod {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    fps: Fps,
    show_menu: bool,
    off: [bool; 4],
    left: Clicks,
    right: Clicks,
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

#[derive(Default)]
struct Clicks {
    last: bool,
    times: VecDeque<Instant>,
}

impl Clicks {
    fn update(&mut self, down: bool) -> usize {
        let now = Instant::now();
        if down && !self.last {
            self.times.push_back(now);
        }
        self.last = down;
        while self
            .times
            .front()
            .is_some_and(|t| now.duration_since(*t) > Duration::from_secs(1))
        {
            self.times.pop_front();
        }
        self.times.len()
    }
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(KEY_MENU, "key.keyboard.right.shift")
                .label("BRINELAND menu")
                .category("BRINELAND")
                .context(KeyConflictContext::InGame),
        );
        for (id, name) in MODULES {
            r.register_key_mapping(
                KeyRegistration::new(id, UNBOUND)
                    .label(&format!("Toggle {name}"))
                    .category("BRINELAND")
                    .context(KeyConflictContext::InGame),
            );
        }
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(brineland_welcome(event.name)));
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let Ok(mut st) = self.state.lock() else { return };
        while host.consume_click(MOD_ID, KEY_MENU) {
            st.show_menu = !st.show_menu;
        }
        for (i, (id, _)) in MODULES.iter().enumerate() {
            while host.consume_click(MOD_ID, id) {
                st.off[i] = !st.off[i];
            }
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let Ok(mut st) = self.state.lock() else { return };
        let d: &mut dyn DrawContext = &mut *event.draw;
        let [_, screen_h] = d.size();

        let down = |name: &str| host.mapping_state(name).is_some_and(|(held, _)| held);
        let cps_left = st.left.update(down("key.attack"));
        let cps_right = st.right.update(down("key.use"));
        let fps = st.fps.tick();

        let mut lines: Vec<String> = vec!["BRINELAND".to_string()];
        if !st.off[0] {
            lines.push(format!("{fps} FPS"));
        }
        if !st.off[1] {
            if let Some(e) = host.camera_entity() {
                if let Some(p) = host.entity_position(e) {
                    lines.push(format!("XYZ {:.1} {:.1} {:.1}", p[0], p[1], p[2]));
                }
                if let Some(yaw) = host.entity_head_yaw(e) {
                    let i = ((yaw / 90.0).round() as i32).rem_euclid(4);
                    let dir = ["South", "West", "North", "East"][i as usize];
                    lines.push(format!("Facing {dir}"));
                }
            }
        }
        panel(d, 4.0, 4.0, &lines);

        if !st.off[2] {
            let y0 = screen_h * 0.35;
            key_box(d, 28.0, y0, 20.0, 20.0, "W", down("key.forward"));
            key_box(d, 6.0, y0 + 22.0, 20.0, 20.0, "A", down("key.left"));
            key_box(d, 28.0, y0 + 22.0, 20.0, 20.0, "S", down("key.back"));
            key_box(d, 50.0, y0 + 22.0, 20.0, 20.0, "D", down("key.right"));
            key_box(d, 6.0, y0 + 44.0, 64.0, 14.0, "SPACE", down("key.jump"));
            let (l, r) = if st.off[3] {
                ("LMB".to_string(), "RMB".to_string())
            } else {
                (format!("L {cps_left}"), format!("R {cps_right}"))
            };
            key_box(d, 6.0, y0 + 60.0, 31.0, 16.0, &l, down("key.attack"));
            key_box(d, 39.0, y0 + 60.0, 31.0, 16.0, &r, down("key.use"));
        } else if !st.off[3] {
            panel(d, 4.0, 60.0, &[format!("CPS {cps_left} | {cps_right}")]);
        }

        if st.show_menu {
            let mut m: Vec<String> = vec!["BRINELAND MENU".to_string()];
            for (i, (_, name)) in MODULES.iter().enumerate() {
                let state = if st.off[i] { "OFF" } else { "ON" };
                m.push(format!("{name}: {state}"));
            }
            m.push("Toggle keys: Options > Controls".to_string());
            let [w, h] = d.size();
            panel(d, w / 2.0 - 70.0, h / 2.0 - 40.0, &m);
        }
    }
}

fn panel(d: &mut dyn DrawContext, x: f32, y: f32, lines: &[String]) {
    let mut w = 0.0f32;
    for l in lines {
        w = w.max(d.text_width(l));
    }
    let w = w + 10.0;
    let h = lines.len() as f32 * 10.0 + 6.0;
    d.fill([x, y, w, h], BG);
    d.fill([x, y, w, 1.0], EDGE);
    d.fill([x, y + h - 1.0, w, 1.0], EDGE);
    d.fill([x, y, 1.0, h], EDGE);
    d.fill([x + w - 1.0, y, 1.0, h], EDGE);
    for (i, l) in lines.iter().enumerate() {
        let color = if i == 0 { MUTED } else { TEXT };
        d.text(l, [x + 5.0, y + 4.0 + i as f32 * 10.0], color, true);
    }
}

fn key_box(d: &mut dyn DrawContext, x: f32, y: f32, w: f32, h: f32, label: &str, down: bool) {
    d.fill([x, y, w, h], if down { LIT } else { BG });
    let tw = d.text_width(label);
    let color = if down { 0xFF0A0A0C } else { TEXT };
    d.text(label, [x + (w - tw) / 2.0, y + (h - 8.0) / 2.0], color, false);
}

fn brineland_welcome(player: &str) -> String {
    format!("§0[§8§lBRINELAND§0] §8» §7Welcome back, §f{player}§7! §8Play in the dark.")
    }
