use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mod_api::*;

const MOD_ID: &str = "brineland";
const KEY_MENU: &str = "open_menu";

const NAMES: [&str; 6] = [
    "FPS",
    "Coordinates",
    "Keystrokes",
    "CPS",
    "Ping",
    "Toggle Sprint",
];
const M_FPS: usize = 0;
const M_COORDS: usize = 1;
const M_KEYS: usize = 2;
const M_CPS: usize = 3;
const M_PING: usize = 4;
const M_SPRINT: usize = 5;

const ABOUT: [&str; 4] = [
    "BRINELAND 0.1.0",
    "Black client mod for Sunrise",
    "HUD, keystrokes, CPS, ping",
    "Made by DCBHEROBRINE",
];

const BG: u32 = 0xF00A0A0C;
const BTN: u32 = 0xFF121216;
const BTN_HOVER: u32 = 0xFF22222A;
const EDGE: u32 = 0xFF27272F;
const TEXT: u32 = 0xFFF4F4F6;
const MUTED: u32 = 0xFF9A9AA6;
const LIT: u32 = 0xFFF4F4F6;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Hud,
    Gameplay,
    About,
}

#[derive(Clone, Copy)]
enum Act {
    Go(Page),
    Toggle(usize),
    Close,
}

struct Mod {
    state: Mutex<State>,
}

impl Default for Mod {
    fn default() -> Self {
        Self { state: Mutex::new(State::default()) }
    }
}

struct State {
    fps: Fps,
    on: [bool; 6],
    page: Page,
    btns: Vec<([f32; 4], Act)>,
    want_close: bool,
    left: Clicks,
    right: Clicks,
}

impl Default for State {
    fn default() -> Self {
        Self {
            fps: Fps::default(),
            on: [true, true, true, true, true, false],
            page: Page::Home,
            btns: Vec::new(),
            want_close: false,
            left: Clicks::default(),
            right: Clicks::default(),
        }
    }
}

impl State {
    fn act(&mut self, act: Act) {
        match act {
            Act::Go(page) => self.page = page,
            Act::Toggle(i) => self.on[i] = !self.on[i],
            Act::Close => self.want_close = true,
        }
    }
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
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(brineland_welcome(event.name)));
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let mut open = false;
        while host.consume_click(MOD_ID, KEY_MENU) {
            open = true;
        }
        let Ok(mut st) = self.state.lock() else { return };

        if open && host.playing() && host.mod_screen().is_none() {
            st.page = Page::Home;
            let _ = host.mod_screen_open(MOD_ID);
        }
        if st.want_close {
            st.want_close = false;
            host.mod_screen_close(MOD_ID);
        }
        if st.on[M_SPRINT]
            && host.playing()
            && host.mod_screen().is_none()
            && host.mapping_state("key.forward").is_some_and(|(held, _)| held)
        {
            let _ = host.set_mapping_down("key.sprint", true);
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
        if st.on[M_FPS] {
            lines.push(format!("{fps} FPS"));
        }
        if st.on[M_PING] {
            if let Some(ms) = ping(host) {
                lines.push(format!("{ms} ms"));
            }
        }
        if st.on[M_COORDS] {
            lines.extend(coords(host));
        }
        panel(d, 4.0, 4.0, &lines);

        if st.on[M_KEYS] {
            let y0 = screen_h * 0.35;
            key_box(d, 28.0, y0, 20.0, 20.0, "W", down("key.forward"));
            key_box(d, 6.0, y0 + 22.0, 20.0, 20.0, "A", down("key.left"));
            key_box(d, 28.0, y0 + 22.0, 20.0, 20.0, "S", down("key.back"));
            key_box(d, 50.0, y0 + 22.0, 20.0, 20.0, "D", down("key.right"));
            key_box(d, 6.0, y0 + 44.0, 64.0, 14.0, "SPACE", down("key.jump"));
            let (l, r) = if st.on[M_CPS] {
                (format!("L {cps_left}"), format!("R {cps_right}"))
            } else {
                ("LMB".to_string(), "RMB".to_string())
            };
            key_box(d, 6.0, y0 + 60.0, 31.0, 16.0, &l, down("key.attack"));
            key_box(d, 39.0, y0 + 60.0, 31.0, 16.0, &r, down("key.use"));
        } else if st.on[M_CPS] {
            let y = screen_h * 0.35;
            panel(d, 4.0, y, &[format!("CPS {cps_left} | {cps_right}")]);
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            return;
        }
        let Ok(mut st) = self.state.lock() else { return };
        draw_menu(&mut *event.draw, &mut st, event.screen.mouse);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        let Ok(mut st) = self.state.lock() else { return Flow::Cancel };
        if event.button == 0 {
            let m = event.screen.mouse;
            let hit = st.btns.iter().find(|(r, _)| inside(*r, m)).map(|(_, a)| *a);
            if let Some(act) = hit {
                st.act(act);
            }
        }
        Flow::Cancel
    }
}

fn ping(_host: &dyn ClientHost) -> Option<u32> {
    None
}

fn coords(host: &dyn ClientHost) -> Vec<String> {
    let mut out = Vec::new();
    let h: &dyn Host = host;
    let Some(player) = host.local_player() else { return out };
    let e = player.entity();
    if let Some([x, y, z]) = e.block_position(h) {
        out.push(format!("XYZ {x} {y} {z}"));
    }
    if let Some([yaw, _]) = e.rotation(h) {
        let i = ((yaw / 90.0).round() as i32).rem_euclid(4);
        let dir = ["South", "West", "North", "East"][i as usize];
        out.push(format!("Facing {dir}"));
    }
    out
}

fn inside(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]
}

fn border(d: &mut dyn DrawContext, x: f32, y: f32, w: f32, h: f32) {
    d.fill([x, y, w, 1.0], EDGE);
    d.fill([x, y + h - 1.0, w, 1.0], EDGE);
    d.fill([x, y, 1.0, h], EDGE);
    d.fill([x + w - 1.0, y, 1.0, h], EDGE);
}

fn layout(
    page: Page,
    w: f32,
    h: f32,
    on: &[bool; 6],
) -> (Vec<([f32; 4], &'static str, Act, Option<bool>)>, [f32; 4]) {
    let mut items: Vec<(&'static str, Act, Option<bool>)> = Vec::new();
    match page {
        Page::Home => {
            items.push(("HUD", Act::Go(Page::Hud), None));
            items.push(("Gameplay", Act::Go(Page::Gameplay), None));
            items.push(("About", Act::Go(Page::About), None));
            items.push(("Close", Act::Close, None));
        }
        Page::Hud => {
            for i in 0..5 {
                items.push((NAMES[i], Act::Toggle(i), Some(on[i])));
            }
            items.push(("Back", Act::Go(Page::Home), None));
        }
        Page::Gameplay => {
            items.push((NAMES[M_SPRINT], Act::Toggle(M_SPRINT), Some(on[M_SPRINT])));
            items.push(("Back", Act::Go(Page::Home), None));
        }
        Page::About => {
            items.push(("Back", Act::Go(Page::Home), None));
        }
    }
    let pw = 190.0;
    let extra = if page == Page::About { ABOUT.len() as f32 * 10.0 + 4.0 } else { 0.0 };
    let ph = 26.0 + extra + items.len() as f32 * 22.0 + 4.0;
    let px = (w - pw) / 2.0;
    let py = (h - ph) / 2.0;
    let mut out = Vec::new();
    for (i, (label, act, state)) in items.into_iter().enumerate() {
        let y = py + 26.0 + extra + i as f32 * 22.0;
        out.push(([px + 6.0, y, pw - 12.0, 18.0], label, act, state));
    }
    (out, [px, py, pw, ph])
}

fn draw_menu(d: &mut dyn DrawContext, st: &mut State, mouse: [f32; 2]) {
    let [w, h] = d.size();
    d.fill([0.0, 0.0, w, h], 0x90000000);
    let (btns, [px, py, pw, ph]) = layout(st.page, w, h, &st.on);
    d.fill([px, py, pw, ph], BG);
    border(d, px, py, pw, ph);
    d.text_scaled("BRINELAND", [px + 8.0, py + 7.0], 1.4, TEXT, true);
    if st.page == Page::About {
        for (i, line) in ABOUT.iter().enumerate() {
            d.text(line, [px + 8.0, py + 26.0 + i as f32 * 10.0], MUTED, false);
        }
    }
    st.btns.clear();
    for (rect, label, act, state) in btns {
        let hover = inside(rect, mouse);
        d.fill(rect, if hover { BTN_HOVER } else { BTN });
        border(d, rect[0], rect[1], rect[2], rect[3]);
        d.text(label, [rect[0] + 6.0, rect[1] + 5.0], TEXT, false);
        if let Some(on) = state {
            let s = if on { "ON" } else { "OFF" };
            let tw = d.text_width(s);
            let color = if on { LIT } else { MUTED };
            d.text(s, [rect[0] + rect[2] - tw - 6.0, rect[1] + 5.0], color, false);
        }
        st.btns.push((rect, act));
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
    border(d, x, y, w, h);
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
