//! Daybreak: a survival client mod for Sunrise. This file connects the game's hooks to the menu.
mod app;
mod borders;
mod chat;
mod clock;
mod dark;
mod doc;
mod features;
mod fx;
mod game;
mod hud;
mod motion;
mod pack;
mod paint;
mod sky;
mod spots;

use app::{Act, App};
use dark::Marks;
use doc::Doc;
use features::{BORDERS, BRIGHT, BRIGHT_KEY, EFFECTS, FIRE, KEYS, LIGHT, LIGHT_KEY, MARK_KEY, MENU_KEY, PICKS, SUPPLIES, ZOOM, ZOOM_KEY};
use game::{Reader, Screen, Want};
use mod_api::*;
use motion::Motion;
use paint::{AWAY, INKS, Painter, Pointer};
use spots::Book;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{fs, path::PathBuf, time::Instant};

/// How strong fullbright is, as the bits of an `f32`. The game reads it while it draws.
static GLOW: AtomicU32 = AtomicU32::new(0);
/// Called from inside the game (`src/mixins/fullbright.rs`) with the night vision it would light the world with. That
/// light is 60% grey at 1, so full white takes a little more.
pub fn night_vision(value: f32) -> f32 {
    value.max(f32::from_bits(GLOW.load(Ordering::Relaxed)) / 0.6)
}

const ID: &str = "daybreak";
const HUD: &str = "daybreak:hud";

struct Day {
    app: App,
    motion: Motion,
    mouse: Pointer,
    reader: Reader,
    marks: Marks,
    last: Option<Instant>,
    file: PathBuf,
    /// This world's waypoints; `None` until we know which world it is.
    book: Option<PathBuf>,
    /// The world `book` belongs to.
    world: String,
    /// The key that opens the menu.
    key: String,
    /// Our screen was open last frame.
    open: bool,
    /// What the clipboard held when the mouse was pressed over our screen.
    clip: Option<String>,
    /// Frames since the world became playable; the first-run card waits for the view to settle.
    settled: u32,
    /// The frame's fraction of a tick, for the attack and item use bars.
    partial: f32,
}
thread_local! {
    // The client's hooks all run on its render thread.
    static DAY: RefCell<Option<Day>> = const { RefCell::new(None) };
    /// Read by the game while we may be drawing, so it stays out of `DAY`.
    static BLUR: Cell<f32> = const { Cell::new(0.) };
    /// How far down the boss bars of this frame reach; the game draws them before our layer.
    static BARS: Cell<f32> = const { Cell::new(0.) };
}
fn with<R>(f: impl FnOnce(&mut Day) -> R) -> Option<R> {
    DAY.with_borrow_mut(|d| d.as_mut().map(f))
}
fn ours(host: &dyn ClientHost) -> bool {
    host.mod_screen() == Some(ID)
}

impl Day {
    fn new(host: &dyn ClientHost) -> Self {
        let file = host.instance_dir().join("config").join("daybreak.txt");
        let saved = fs::read_to_string(&file).ok();
        let doc = saved.as_deref().map(Doc::read).unwrap_or_default();
        let mut day = Self {
            app: App::new(doc, saved.is_none()), motion: Motion::default(), mouse: Pointer::default(), reader: Reader::default(), marks: Marks::default(),
            last: None, file, book: None, world: String::new(), key: String::new(), open: false, clip: None, settled: 0, partial: 0.,
        };
        day.read_keys(host);
        day
    }
    fn read_keys(&mut self, host: &dyn ClientHost) {
        for (key, cap) in KEYS.iter().zip(&mut self.app.keys) {
            let now = host.mod_key(ID, key.id).map_or_else(|| key.default.to_owned(), |k| k.0);
            (cap.label, cap.changed) = (game::key_name(host, &now), now != key.default);
            if key.id == KEYS[MENU_KEY].id {
                self.key = now;
            }
        }
    }
    /// Opens this world's waypoints, as soon as the game says it is another world than before. Asking every time
    /// means the marks of one world can never end up in the file of the next.
    fn find_book(&mut self, host: &dyn ClientHost) {
        let Some(world) = game::world_id(host).filter(|w| *w != self.world) else { return };
        if self.book.is_some() {
            self.save();
        }
        let file = spots::file(&host.instance_dir().join("sunrise-mod-data").join(ID), &world);
        self.app.enter(Book::read(&spots::read_any(&file), INKS.len()));
        (self.book, self.world) = (Some(file), world);
    }
    fn save(&self) {
        if let Err(e) = self.app.doc.save(&self.file) {
            eprintln!("[daybreak] could not save {}: {e}", self.file.display());
        }
        let Some(file) = &self.book else { return };
        // A world without waypoints leaves no file behind.
        if self.app.book == Book::default() && !file.exists() {
            return;
        }
        if let Err(e) = spots::write_whole(file, &self.app.book.write()) {
            eprintln!("[daybreak] could not save {}: {e}", file.display());
        }
    }
    fn draw(&mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
        if !self.reader.frame(host, self.partial) {
            return;
        }
        self.reader.world.bars = BARS.take();
        let now = Instant::now();
        let dt = self.last.replace(now).map_or(0., |l| (now - l).as_secs_f32());
        self.motion.begin(dt);
        self.mouse.begin(mouse);
        let size = draw.size();
        let px = host.gui_scale().unwrap_or(2).max(1) as f32;
        self.app.clip = self.clip.clone();
        let mut screen = Screen { host, draw, stacks: &self.reader.stacks, items: &self.reader.items };
        self.app.frame(&mut Painter::new(&mut screen, &mut self.motion, &mut self.mouse, px, size), &self.reader.world);
        self.mouse.end();
        let mut sounds = std::mem::take(&mut self.app.sounds);
        sounds.dedup();
        for s in sounds.into_iter().filter(|_| !self.app.muted()) {
            game::play(host, s);
        }
    }
}

#[derive(Default)]
struct Daybreak;

#[mod_api::sunrise_mod]
impl Hooks for Daybreak {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for key in &KEYS {
            r.register_key_mapping(KeyRegistration::new(key.id, key.default).label(key.label));
        }
    }
    fn register_gui_layers(&self, _: &RegistrationContext, e: &mut RegisterGuiLayersEvent<'_>) {
        e.layers.push(GuiLayer { id: HUD.into(), placement: GuiLayerPlacement::AboveAll });
    }
    fn client_stopping(&self, _: &mut dyn ClientHost, _: &mut ClientStoppingEvent) {
        with(|d| if !d.app.welcome { d.save() });
    }
    fn client_player_logging_in(&self, _: &mut dyn ClientHost, _: &mut ClientPlayerLoggingInEvent) {
        with(|d| {
            d.settled = 0;
            d.reader.forget();
            d.marks.clear();
        });
    }
    fn client_player_logging_out(&self, _: &mut dyn ClientHost, _: &mut ClientPlayerLoggingOutEvent) {
        with(|d| {
            if !d.app.welcome {
                d.save();
            }
            (d.book, d.world) = (None, String::new());
        });
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        with(|d| {
            // The menu shows these with the player's own things before they are switched on.
            let (arranging, on) = (d.app.busy(), &d.app.doc.on);
            let want = Want { effects: on[EFFECTS], supplies: on[SUPPLIES] || arranging, picks: on[PICKS] };
            let dimension = d.reader.world.dimension.clone();
            d.reader.tick(host, want);
            if d.reader.world.dimension != dimension {
                d.marks.clear();
            }
            for (item, name, count) in std::mem::take(&mut d.reader.gained) {
                d.app.picked(item, name, count);
            }
            if d.app.showing(LIGHT) {
                let radius = i32::from(d.app.doc.get(LIGHT, "far"));
                d.reader.scan(host, &mut d.marks, radius);
            }
            d.find_book(host);
            if d.book.is_some() {
                d.app.tick(&d.reader.world);
            }
        });
    }

    /// Opening, closing and binding need the game itself, so they wait for this moment and never happen while `DAY` is borrowed.
    fn render_frame_pre(&self, host: &mut dyn ClientHost, e: &mut RenderFramePreEvent) {
        let pressed = host.consume_click(ID, KEYS[MENU_KEY].id);
        let mark = host.consume_click(ID, KEYS[MARK_KEY].id);
        let zoom = host.is_down(ID, KEYS[ZOOM_KEY].id);
        let switches = [(BRIGHT, BRIGHT_KEY), (LIGHT, LIGHT_KEY)].map(|(i, k)| (i, host.consume_click(ID, KEYS[k].id)));
        let playing = host.playing() && host.local_player().is_some();
        let open = ours(host);
        // The game's folder cannot be read before there is a world.
        if host.local_player().is_some() && DAY.with_borrow(Option::is_none) {
            let day = Day::new(host);
            DAY.set(Some(day));
        }
        let Some((want, acts)) = with(|d| {
            let dt = e.elapsed.as_secs_f32();
            d.partial = e.world_partial_tick;
            d.app.look(dt, zoom && playing);
            for (i, _) in switches.into_iter().filter(|s| s.1 && playing) {
                d.app.press(i);
            }
            GLOW.store(d.app.glow(dt).to_bits(), Ordering::Relaxed);
            d.marks.step(dt, d.reader.world.pos, d.app.showing(LIGHT), d.app.reduced());
            if mark && playing {
                d.find_book(host);
                if d.book.is_some() {
                    d.app.mark(&d.reader.world);
                }
            }
            if d.open && !open {
                d.mouse.drop_all();
                d.app.closed();
            }
            if !open {
                d.clip = None;
            }
            d.open = open;
            d.settled = if playing { d.settled.saturating_add(1) } else { 0 };
            let first = d.app.welcome && d.settled > 90;
            (playing && !open && (pressed || first), std::mem::take(&mut d.app.acts))
        }) else {
            return;
        };
        for act in acts {
            match act {
                Act::Close => host.mod_screen_close(ID),
                Act::Save => {
                    with(|d| d.save());
                }
                Act::Bind(k, key) => {
                    let done = host.set_mod_key(ID, KEYS[k].id, &key, ClientModifiers::default());
                    if let Err(e) = done {
                        eprintln!("[daybreak] could not bind {key}: {e:?}");
                    }
                    with(|d| d.read_keys(host));
                }
                Act::ResetKey(k) => {
                    let _ = host.reset_mod_key(ID, KEYS[k].id);
                    with(|d| d.read_keys(host));
                }
            }
        }
        if want && host.mod_screen_open(ID) {
            with(|d| {
                d.read_keys(host);
                d.mouse.drop_all();
                d.open = true;
                d.app.opened();
            });
        }
    }

    fn compute_fov(&self, _: &dyn ClientHost, e: &mut ComputeFovEvent) {
        with(|d| e.degrees = d.app.fov(e.degrees));
    }
    fn calculate_player_turn(&self, _: &dyn ClientHost, e: &mut CalculatePlayerTurnEvent) {
        with(|d| e.mouse_sensitivity = d.app.sensitivity(e.mouse_sensitivity));
    }
    fn mouse_scrolling(&self, host: &mut dyn ClientHost, e: &mut MouseScrollingEvent) -> Flow {
        let held = host.is_down(ID, KEYS[ZOOM_KEY].id) && e.scroll[1] != 0.;
        if held && with(|d| d.app.doc.on[ZOOM].then(|| d.app.zoom_by(e.scroll[1] > 0.))).flatten().is_some() { Flow::Cancel } else { Flow::Continue }
    }

    fn submit_custom_geometry(&self, _: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
        let Some((quads, lines)) = with(|d| {
            let night = d.app.doc.is(LIGHT, "night");
            let quad = |p: dark::Patch| WorldQuad::new(p.corners, ((p.alpha * 255.) as u32) << 24 | p.color, WorldDepth::Tested);
            let quads: Vec<WorldQuad> = if d.marks.is_empty() {
                Vec::new()
            } else {
                d.marks.patches(e.view.camera, night).into_iter().map(quad).collect()
            };
            let lines = if d.app.doc.on[BORDERS] {
                borders::lines(d.reader.world.pos, i32::from(d.app.doc.get(BORDERS, "far")))
            } else {
                Vec::new()
            };
            (quads, lines)
        }) else {
            return;
        };
        if !quads.is_empty() {
            // Other mods share this space; when it is full the marks wait for the next frame.
            let room = e.draw.usage();
            let room = room.quad_capacity.saturating_sub(room.quads) as usize;
            let _ = e.draw.quads(&quads[..quads.len().min(room)]);
        }
        if !lines.is_empty() {
            let room = e.draw.usage();
            let room = room.line_capacity.saturating_sub(room.lines) as usize;
            let _ = e.draw.lines(&lines[..lines.len().min(room)]);
        }
    }
    fn mouse_button_pre(&self, host: &mut dyn ClientHost, e: &mut MouseButtonPreEvent) -> Flow {
        if e.pressed && host.playing() {
            let now = host.millis();
            if e.button == 0 {
                with(|d| {
                    d.reader.swing();
                    d.reader.click(e.button, now);
                });
            } else if e.button == 1 {
                with(|d| d.reader.click(e.button, now));
            }
        }
        Flow::Continue
    }
    fn render_fog(&self, host: &dyn ClientHost, e: &mut RenderFogEvent<'_>) {
        with(|d| fx::fog(host, &d.app.doc, e));
    }
    fn compute_fov_modifier(&self, _host: &dyn ClientHost, e: &mut ComputeFovModifierEvent<'_>) {
        with(|d| fx::fov(&d.app.doc, e));
    }
    fn render_hand(&self, _host: &dyn ClientHost, _e: &mut RenderHandEvent<'_, '_>) -> Flow {
        if with(|d| fx::hide_hand(&d.app.doc)) == Some(true) { Flow::Cancel } else { Flow::Continue }
    }
    fn block_highlight(&self, _host: &dyn ClientHost, _e: &mut BlockHighlightEvent) -> Flow {
        if with(|d| fx::hide_outline(&d.app.doc)) == Some(true) { Flow::Cancel } else { Flow::Continue }
    }
    fn client_chat_received(&self, host: &mut dyn ClientHost, e: &mut ClientChatReceivedEvent<'_>) -> Flow {
        if !e.overlay {
            let now = host.clock().map(|c| c.day_time);
            with(|d| chat::stamp(&d.app.doc, now.unwrap_or(d.reader.world.time), e.message));
        }
        Flow::Continue
    }
    fn extract_block_screen_effect(&self, _: &dyn ClientHost, e: &mut ExtractBlockScreenEffectEvent) -> Flow {
        if e.effect == BlockScreenEffect::Fire && with(|d| d.app.doc.on[FIRE]) == Some(true) {
            e.custom_draw = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn block_screen_effect_draw(&self, _: &dyn ClientHost, e: &mut BlockScreenEffectDrawEvent<'_>) {
        if e.effect == BlockScreenEffect::Fire && with(|d| d.app.doc.on[FIRE] && d.app.doc.get(FIRE, "how") == 0) == Some(true) {
            game::low_fire(e.draw);
        }
    }
    fn customize_boss_event_progress(&self, _: &dyn ClientHost, e: &mut CustomizeBossEventProgressEvent<'_>) -> Flow {
        BARS.set(BARS.get().max(e.y as f32 + 7.));
        Flow::Continue
    }

    fn gui_layer_pre(&self, _: &dyn ClientHost, e: &mut GuiLayerPreEvent<'_>) -> Flow {
        // Our list of effects replaces the game's icons.
        if e.layer == "minecraft:effects" && with(|d| d.app.doc.on[EFFECTS] && !d.app.welcome) == Some(true) { Flow::Cancel } else { Flow::Continue }
    }
    fn gui_layer_draw(&self, host: &dyn ClientHost, e: &mut GuiLayerDrawEvent<'_>) {
        // While our screen is open it draws these itself, sharp, over the blur.
        if e.layer == HUD && !ours(host) && (!host.debug_overlay_visible() || with(|d| d.app.busy()) == Some(true)) {
            with(|d| d.draw(host, e.draw, AWAY));
        }
    }
    fn menu_background(&self, host: &dyn ClientHost, e: &mut MenuBackgroundEvent<'_>) {
        if ours(host) {
            *e.radius = Some(BLUR.get()).filter(|r| *r > 0.1);
        }
    }
    fn screen_render_post(&self, host: &dyn ClientHost, e: &mut ScreenRenderPostEvent<'_>) {
        if !ours(host) {
            return;
        }
        if BLUR.get() > 0.1 {
            host.apply_screen_blur();
        }
        let mouse = e.screen.mouse;
        let blur = with(|d| {
            d.draw(host, e.draw, mouse);
            d.app.blur()
        });
        BLUR.set(blur.unwrap_or(0.));
    }

    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, e: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        if !ours(host) {
            return Flow::Continue;
        }
        with(|d| match e.button {
            0 => {
                // Read now: the clipboard is only there while a key or mouse event is handled.
                d.clip = host.clipboard_text();
                d.mouse.press(e.screen.mouse);
            }
            // While a key is asked for, the other mouse buttons count as keys.
            1 => d.app.bind("key.mouse.right"),
            2 => d.app.bind("key.mouse.middle"),
            n => d.app.bind(&format!("key.mouse.{}", n + 1)),
        });
        Flow::Cancel
    }
    fn screen_mouse_button_released_pre(&self, host: &dyn ClientHost, e: &mut ScreenMouseButtonReleasedPreEvent<'_>) -> Flow {
        if !ours(host) {
            return Flow::Continue;
        }
        if e.button == 0 {
            with(|d| d.mouse.release(e.screen.mouse));
        }
        Flow::Cancel
    }
    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, e: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        if !ours(host) {
            return Flow::Continue;
        }
        with(|d| d.mouse.turn(e.scroll[1] as f32));
        Flow::Cancel
    }
    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, e: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if !ours(host) {
            return Flow::Continue;
        }
        // Control, or Command on a Mac.
        let ctrl = e.modifiers & (2 | 8) != 0;
        let took = with(|d| {
            if ctrl && e.key == "key.keyboard.v" && !e.repeat && let Some(clip) = host.clipboard_text() && d.app.paste(Some(&clip)) {
                return true;
            }
            let key = d.key.clone();
            d.app.key(e.key, ctrl, e.repeat, &key)
        });
        if took == Some(true) { Flow::Cancel } else { Flow::Continue }
    }
    fn screen_char_typed_pre(&self, host: &dyn ClientHost, e: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        if !ours(host) {
            return Flow::Continue;
        }
        if e.modifiers & (2 | 4 | 8) == 0 {
            with(|d| d.app.typed(e.c));
        }
        Flow::Cancel
    }
}