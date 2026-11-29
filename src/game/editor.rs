//! The chamber editor: make a new chamber of a chosen size (or start from
//! one of the ten), paint tiles with the keyboard, the mouse or a pad, set
//! the header fields, check it, try it out and save it to
//! `~/.local/share/nirux-iii/chambers/` in the same format as the built-in
//! chambers.
use super::chamber::{self, Chamber, MAX_H, MAX_W, MIN_H, MIN_W, TILES};
use super::sim::{kind_of, TransState, K};
use super::tiles::{self, Ctx, T};
use super::Mouse;
use crate::audio::Cmd;
use crate::fb::{text_w, Fb, H, W};
use crate::input::Input;
use crate::palette::*;
use crate::sfx::Sfx;
use std::path::PathBuf;

const K_F1: u32 = 0xffbe;
const K_F2: u32 = 0xffbf;
const K_F3: u32 = 0xffc0;
const K_F4: u32 = 0xffc1;
const K_F5: u32 = 0xffc2;
const K_F6: u32 = 0xffc3;
const K_TAB: u32 = 0xff09;
const K_BACKSPACE: u32 = 0xff08;
const K_DELETE: u32 = 0xffff;
const K_RETURN: u32 = 0xff0d;
const K_ENTER: u32 = 0xff8d;
const K_ESC: u32 = 0xff1b;

const TOP: i32 = 16;
const BOTTOM: i32 = 10;

/// The tiles a number key picks: 0 the exit, 1 dirt, 2 empty, 3 bedrock,
/// 4 wall, 5 block, 6 bit, 7 orphan, 8 daemon, 9 the start.
const QUICK: [u8; 10] = *b"X. W#o*qdP";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Choosing the size of a new chamber, or one to start from.
    New,
    Paint,
    Props,
    Menu,
    Help,
    Check,
}

pub enum Action {
    Stay,
    Leave,
    Test(Box<Chamber>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Name,
    Quota(usize),
    Time(usize),
    Music,
    Look,
    Dark,
    Bells,
    BellEvery,
    GravityTime,
    StaticMax,
    StaticFast,
    Transcode,
    ForkEvery,
    ForkMax,
    Echo(usize),
    Static(usize),
    Tip(usize),
    Width,
    Height,
    Back,
}

const FIELDS: &[Field] = &[
    Field::Name,
    Field::Quota(0),
    Field::Quota(1),
    Field::Quota(2),
    Field::Time(0),
    Field::Time(1),
    Field::Time(2),
    Field::Music,
    Field::Look,
    Field::Dark,
    Field::Bells,
    Field::BellEvery,
    Field::GravityTime,
    Field::StaticMax,
    Field::StaticFast,
    Field::Transcode,
    Field::ForkEvery,
    Field::ForkMax,
    Field::Echo(0),
    Field::Echo(1),
    Field::Static(0),
    Field::Static(1),
    Field::Tip(0),
    Field::Tip(1),
    Field::Width,
    Field::Height,
    Field::Back,
];

const BELLS: &[&[&str]] = &[
    &[],
    &["swap"],
    &["gravity"],
    &["wake"],
    &["swap", "wake"],
    &["swap", "gravity"],
    &["gravity", "wake"],
    &["swap", "gravity", "wake"],
];

const MENU: &[&str] = &[
    "BACK TO THE CHAMBER",
    "PROPERTIES",
    "CHECK",
    "TRY IT OUT",
    "SAVE",
    "NEW CHAMBER",
    "HELP",
    "LEAVE THE EDITOR",
];

pub struct Editor {
    pub ch: Chamber,
    pub path: Option<PathBuf>,
    pub mode: Mode,
    /// The new chamber's size and what it starts from (0 empty, n the
    /// built-in chamber n).
    new_w: usize,
    new_h: usize,
    new_from: usize,
    new_sel: usize,
    cx: i32,
    cy: i32,
    cam: (i32, i32),
    brush: usize,
    zoom: bool,
    sel: usize,
    field_top: usize,
    /// Typing into a text field.
    edit: Option<String>,
    msg: Option<(String, u8, u32)>,
    pub dirty: bool,
    undo: Vec<Vec<u8>>,
    painting: bool,
    problems: Vec<String>,
    mouse: (i32, i32, bool),
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

impl Editor {
    pub fn new() -> Editor {
        Editor {
            ch: Chamber::blank(40, 22),
            path: None,
            mode: Mode::New,
            new_w: 40,
            new_h: 22,
            new_from: 0,
            new_sel: 0,
            cx: 1,
            cy: 1,
            cam: (0, 0),
            brush: 1,
            zoom: false,
            sel: 0,
            field_top: 0,
            edit: None,
            msg: None,
            dirty: false,
            undo: Vec::new(),
            painting: false,
            problems: Vec::new(),
            mouse: (0, 0, false),
        }
    }

    /// Open a chamber (from "Your chambers").
    pub fn open(&mut self, c: Chamber, path: Option<PathBuf>) {
        self.ch = c;
        self.path = path;
        self.mode = Mode::Paint;
        self.cx = 1;
        self.cy = 1;
        self.dirty = false;
        self.undo.clear();
    }

    /// Whether letter keys are being typed into a field.
    pub fn typing(&self) -> bool {
        self.edit.is_some()
    }

    fn say(&mut self, s: impl Into<String>, c: u8) {
        self.msg = Some((s.into(), c, 180));
    }

    fn brush_char(&self) -> u8 {
        TILES[self.brush].0
    }

    fn tile_px(&self) -> i32 {
        if self.zoom {
            ((W - 8) / self.ch.w as i32)
                .min((H - TOP - BOTTOM - 4) / self.ch.h as i32)
                .clamp(2, 8)
        } else {
            T
        }
    }

    /// Where the chamber is drawn: the offset of tile (0, 0).
    fn origin(&self) -> (i32, i32) {
        let k = self.tile_px();
        let (ww, wh) = (self.ch.w as i32 * k, self.ch.h as i32 * k);
        let view_h = H - TOP - BOTTOM;
        if self.zoom {
            ((W - ww) / 2, TOP + (view_h - wh) / 2)
        } else {
            let ox = if ww <= W { (W - ww) / 2 } else { -self.cam.0 };
            let oy = if wh <= view_h {
                TOP + (view_h - wh) / 2
            } else {
                TOP - self.cam.1
            };
            (ox, oy)
        }
    }

    fn follow(&mut self) {
        let k = T;
        let (ww, wh) = (self.ch.w as i32 * k, self.ch.h as i32 * k);
        let view_h = H - TOP - BOTTOM;
        let (px, py) = (self.cx * k, self.cy * k);
        if px - self.cam.0 < 32 {
            self.cam.0 = px - 32;
        }
        if px - self.cam.0 > W - 48 {
            self.cam.0 = px - W + 48;
        }
        if py - self.cam.1 < 32 {
            self.cam.1 = py - 32;
        }
        if py - self.cam.1 > view_h - 48 {
            self.cam.1 = py - view_h + 48;
        }
        self.cam.0 = self.cam.0.clamp(0, (ww - W).max(0));
        self.cam.1 = self.cam.1.clamp(0, (wh - view_h).max(0));
    }

    fn snapshot(&mut self) {
        if self.undo.last() != Some(&self.ch.map) {
            self.undo.push(self.ch.map.clone());
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
        }
    }

    /// Set the tile under the cursor. A second start or exit moves it.
    fn paint(&mut self, x: i32, y: i32, c: u8, cmds: &mut Vec<Cmd>) {
        let (w, h) = (self.ch.w as i32, self.ch.h as i32);
        if x < 0 || y < 0 || x >= w || y >= h {
            return;
        }
        let i = (y * w + x) as usize;
        if self.ch.map[i] == c {
            return;
        }
        if !self.painting {
            self.snapshot();
            self.painting = true;
        }
        if c == b'P' || c == b'X' {
            for m in self.ch.map.iter_mut() {
                if *m == c {
                    *m = b' ';
                }
            }
        }
        self.ch.map[i] = c;
        self.dirty = true;
        cmds.push(Cmd::Sfx(Sfx::Paint));
    }

    fn resize(&mut self, w: usize, h: usize) {
        let (w, h) = (w.clamp(MIN_W, MAX_W), h.clamp(MIN_H, MAX_H));
        if (w, h) == (self.ch.w, self.ch.h) {
            return;
        }
        self.snapshot();
        let mut map = vec![b'.'; w * h];
        for y in 0..h {
            for x in 0..w {
                map[y * w + x] = if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                    b'W'
                } else if x < self.ch.w - 1 && y < self.ch.h - 1 {
                    self.ch.at(x, y)
                } else {
                    b'.'
                };
            }
        }
        self.ch.w = w;
        self.ch.h = h;
        self.ch.map = map;
        self.undo.clear();
        self.cx = self.cx.min(w as i32 - 1);
        self.cy = self.cy.min(h as i32 - 1);
        self.dirty = true;
    }

    pub fn save(&mut self) -> Result<PathBuf, String> {
        let r = match &self.path {
            Some(p) => crate::config::write_atomic(p, &self.ch.to_text()).map(|_| p.clone()),
            None => {
                // A new file named after the chamber, never over another.
                let dir = crate::config::chambers_dir();
                let _ = std::fs::create_dir_all(&dir);
                let stem = self.ch.file_stem();
                let mut p = dir.join(format!("{stem}.txt"));
                let mut n = 2;
                while p.exists() {
                    p = dir.join(format!("{stem}-{n}.txt"));
                    n += 1;
                }
                crate::config::write_atomic(&p, &self.ch.to_text()).map(|_| p)
            }
        };
        match r {
            Ok(p) => {
                self.path = Some(p.clone());
                self.dirty = false;
                Ok(p)
            }
            Err(e) => Err(e.to_string()),
        }
    }

    fn check(&mut self) -> bool {
        self.problems = self.ch.validate();
        self.mode = Mode::Check;
        self.problems.is_empty()
    }

    pub fn update(
        &mut self,
        inp: &Input,
        keys: &[u32],
        mouse: &Mouse,
        cmds: &mut Vec<Cmd>,
    ) -> Action {
        if let Some(m) = self.msg.as_mut() {
            m.2 = m.2.saturating_sub(1);
            if m.2 == 0 {
                self.msg = None;
            }
        }
        if self.edit.is_some() {
            self.typing_keys(keys, cmds);
            return Action::Stay;
        }
        let ok = inp.p_fire || inp.p_jump || keys.contains(&K_RETURN) || keys.contains(&K_ENTER);
        let back = keys.contains(&K_ESC) || (inp.p_back && !keys.contains(&0x70));
        match self.mode {
            Mode::New => return self.update_new(inp, ok, back, cmds),
            Mode::Help | Mode::Check => {
                if ok || back || inp.p_start || inp.p_special {
                    self.mode = Mode::Paint;
                    cmds.push(Cmd::Sfx(Sfx::MenuMove));
                }
            }
            Mode::Menu => {
                let n = MENU.len();
                if inp.p_up {
                    self.sel = (self.sel + n - 1) % n;
                    cmds.push(Cmd::Sfx(Sfx::MenuMove));
                }
                if inp.p_down {
                    self.sel = (self.sel + 1) % n;
                    cmds.push(Cmd::Sfx(Sfx::MenuMove));
                }
                if back {
                    self.mode = Mode::Paint;
                } else if ok {
                    cmds.push(Cmd::Sfx(Sfx::MenuSelect));
                    match self.sel {
                        0 => self.mode = Mode::Paint,
                        1 => {
                            self.mode = Mode::Props;
                            self.sel = 0;
                            self.field_top = 0;
                        }
                        2 => {
                            self.check();
                        }
                        3 => return self.try_out(),
                        4 => self.do_save(),
                        5 => {
                            self.mode = Mode::New;
                            self.new_sel = 0;
                        }
                        6 => self.mode = Mode::Help,
                        _ => return Action::Leave,
                    }
                }
            }
            Mode::Props => self.update_props(inp, ok, back, cmds),
            Mode::Paint => return self.update_paint(inp, keys, mouse, ok, back, cmds),
        }
        Action::Stay
    }

    fn do_save(&mut self) {
        match self.save() {
            Ok(p) => {
                let f = p
                    .file_name()
                    .map(|s| s.to_string_lossy().to_ascii_uppercase())
                    .unwrap_or_default();
                let note = if self.ch.validate().is_empty() {
                    format!("SAVED {f}")
                } else {
                    format!("SAVED {f}, UNFINISHED")
                };
                self.say(note, LGREEN);
            }
            Err(e) => self.say(format!("NOT SAVED: {}", e.to_ascii_uppercase()), LRED),
        }
        self.mode = Mode::Paint;
    }

    fn try_out(&mut self) -> Action {
        if self.check() {
            self.mode = Mode::Paint;
            Action::Test(Box::new(self.ch.clone()))
        } else {
            Action::Stay
        }
    }

    fn update_new(&mut self, inp: &Input, ok: bool, back: bool, cmds: &mut Vec<Cmd>) -> Action {
        if inp.p_up {
            self.new_sel = (self.new_sel + 4) % 5;
        }
        if inp.p_down {
            self.new_sel = (self.new_sel + 1) % 5;
        }
        let d = inp.p_right as i32 - inp.p_left as i32;
        if d != 0 {
            cmds.push(Cmd::Sfx(Sfx::MenuMove));
            match self.new_sel {
                0 => {
                    self.new_w =
                        (self.new_w as i32 + d * 2).clamp(MIN_W as i32, MAX_W as i32) as usize
                }
                1 => {
                    self.new_h =
                        (self.new_h as i32 + d * 2).clamp(MIN_H as i32, MAX_H as i32) as usize
                }
                2 => self.new_from = (self.new_from as i32 + d).rem_euclid(11) as usize,
                _ => {}
            }
        }
        if back {
            return Action::Leave;
        }
        if ok {
            cmds.push(Cmd::Sfx(Sfx::MenuSelect));
            match self.new_sel {
                4 => return Action::Leave,
                _ => {
                    let c = if self.new_from > 0 {
                        let mut c = chamber::builtin(self.new_from - 1);
                        c.name = format!("MY {}", c.name)
                            .chars()
                            .take(chamber::NAME_MAX)
                            .collect();
                        c
                    } else {
                        let mut c = Chamber::blank(self.new_w, self.new_h);
                        c.name = "MY CHAMBER".into();
                        c
                    };
                    self.open(c, None);
                    self.dirty = true;
                    self.say("F1 OR START: HELP AND THE MENU", YELLOW);
                }
            }
        }
        Action::Stay
    }

    fn update_paint(
        &mut self,
        inp: &Input,
        keys: &[u32],
        mouse: &Mouse,
        ok: bool,
        back: bool,
        cmds: &mut Vec<Cmd>,
    ) -> Action {
        if back || inp.p_start {
            self.mode = Mode::Menu;
            self.sel = 0;
            cmds.push(Cmd::Sfx(Sfx::MenuMove));
            return Action::Stay;
        }
        let n = TILES.len();
        for &k in keys {
            match k {
                K_F1 => self.mode = Mode::Help,
                K_F2 => self.do_save(),
                K_F3 => {
                    self.mode = Mode::Props;
                    self.sel = 0;
                    self.field_top = 0;
                }
                K_F4 => {
                    self.check();
                }
                K_F5 => return self.try_out(),
                K_F6 => self.zoom = !self.zoom,
                K_TAB | 0x5d => self.brush = (self.brush + 1) % n,
                0x5b => self.brush = (self.brush + n - 1) % n,
                0x30..=0x39 => {
                    let c = QUICK[(k - 0x30) as usize];
                    if let Some(i) = TILES.iter().position(|t| t.0 == c) {
                        self.brush = i;
                    }
                }
                K_BACKSPACE | K_DELETE => {
                    let (x, y) = (self.cx, self.cy);
                    self.paint(x, y, b' ', cmds);
                    self.painting = false;
                }
                0x75 => {
                    if let Some(m) = self.undo.pop() {
                        if m.len() == self.ch.map.len() {
                            self.ch.map = m;
                            self.say("UNDONE", GREY);
                        }
                    }
                }
                0x7a if !inp.jump => {}
                _ => {}
            }
        }
        if inp.p_special {
            self.brush = (self.brush + 1) % n;
            cmds.push(Cmd::Sfx(Sfx::MenuMove));
        }
        // Move the cursor: one tile per press, then repeating.
        let (w, h) = (self.ch.w as i32, self.ch.h as i32);
        let mv = |p: bool| p;
        let (mut dx, mut dy) = (0, 0);
        if mv(inp.p_left) {
            dx = -1;
        }
        if mv(inp.p_right) {
            dx = 1;
        }
        if mv(inp.p_up) {
            dy = -1;
        }
        if mv(inp.p_down) {
            dy = 1;
        }
        self.cx = (self.cx + dx).clamp(0, w - 1);
        self.cy = (self.cy + dy).clamp(0, h - 1);
        // The pointer: it moves the cursor; left paints, right clears,
        // middle picks up the tile, the wheel turns the brush.
        if mouse.on && (mouse.moved || mouse.held.iter().any(|&b| b)) {
            let (ox, oy) = self.origin();
            let k = self.tile_px();
            let (tx, ty) = ((mouse.x - ox).div_euclid(k), (mouse.y - oy).div_euclid(k));
            if mouse.y >= TOP && mouse.y < H - BOTTOM && tx >= 0 && ty >= 0 && tx < w && ty < h {
                self.cx = tx;
                self.cy = ty;
            }
        }
        self.mouse = (mouse.x, mouse.y, mouse.on);
        if mouse.wheel != 0 {
            self.brush = (self.brush as i32 + mouse.wheel).rem_euclid(n as i32) as usize;
        }
        if mouse.pressed[1] {
            let c = self.ch.at(self.cx as usize, self.cy as usize);
            if let Some(i) = TILES.iter().position(|t| t.0 == c) {
                self.brush = i;
            }
        }
        let over_map = mouse.y >= TOP && mouse.y < H - BOTTOM;
        // A press counts even when it was let go within the same frame.
        let paint_held = inp.fire
            || inp.jump
            || inp.p_fire
            || inp.p_jump
            || ((mouse.held[0] || mouse.pressed[0]) && over_map);
        let clear_held = (mouse.held[2] || mouse.pressed[2]) && over_map;
        if paint_held {
            let (x, y, c) = (self.cx, self.cy, self.brush_char());
            self.paint(x, y, c, cmds);
        } else if clear_held {
            let (x, y) = (self.cx, self.cy);
            self.paint(x, y, b' ', cmds);
        } else {
            self.painting = false;
        }
        let _ = ok;
        if !self.zoom {
            self.follow();
        }
        Action::Stay
    }

    fn field_text(&self, f: Field) -> (String, String) {
        let c = &self.ch;
        let d = ["EASY", "NORMAL", "HARD"];
        let line = |v: &Vec<String>, i: usize| v.get(i).cloned().unwrap_or_default();
        match f {
            Field::Name => ("NAME".into(), c.name.clone()),
            Field::Quota(i) => (format!("BITS {}", d[i]), c.quota[i].to_string()),
            Field::Time(i) => (format!("TIME {}", d[i]), format!("{} S", c.time[i])),
            Field::Music => ("MUSIC".into(), c.music.to_ascii_uppercase()),
            Field::Look => ("LOOK".into(), c.look.to_ascii_uppercase()),
            Field::Dark => ("DARK".into(), if c.dark { "YES" } else { "NO" }.into()),
            Field::Bells => (
                "BELLS".into(),
                if c.bells.is_empty() {
                    "NONE".into()
                } else {
                    c.bells.join(" ").to_ascii_uppercase()
                },
            ),
            Field::BellEvery => ("BELL EVERY".into(), format!("{} S", c.bell_every)),
            Field::GravityTime => ("GRAVITY TURNED".into(), format!("{} S", c.gravity_time)),
            Field::StaticMax => ("STATIC MAX".into(), c.static_max.to_string()),
            Field::StaticFast => ("STATIC FAST AT".into(), format!("{} S", c.static_fast)),
            Field::Transcode => ("TRANSCODER".into(), format!("{} S", c.transcode)),
            Field::ForkEvery => ("FORK SPLITS EVERY".into(), format!("{} S", c.fork_every)),
            Field::ForkMax => ("FORKS AT MOST".into(), c.fork_max.to_string()),
            Field::Echo(i) => (format!("ECHO {}", i + 1), line(&c.echo, i)),
            Field::Static(i) => (format!("STATIC {}", i + 1), line(&c.static_says, i)),
            Field::Tip(i) => (format!("TIP {}", i + 1), line(&c.tip, i)),
            Field::Width => ("WIDTH".into(), c.w.to_string()),
            Field::Height => ("HEIGHT".into(), c.h.to_string()),
            Field::Back => ("BACK".into(), String::new()),
        }
    }

    fn is_text(f: Field) -> bool {
        matches!(
            f,
            Field::Name | Field::Echo(_) | Field::Static(_) | Field::Tip(_)
        )
    }

    fn update_props(&mut self, inp: &Input, ok: bool, back: bool, cmds: &mut Vec<Cmd>) {
        let n = FIELDS.len();
        if inp.p_up {
            self.sel = (self.sel + n - 1) % n;
            cmds.push(Cmd::Sfx(Sfx::MenuMove));
        }
        if inp.p_down {
            self.sel = (self.sel + 1) % n;
            cmds.push(Cmd::Sfx(Sfx::MenuMove));
        }
        if self.sel < self.field_top {
            self.field_top = self.sel;
        }
        if self.sel >= self.field_top + 14 {
            self.field_top = self.sel - 13;
        }
        if back {
            self.mode = Mode::Paint;
            return;
        }
        let f = FIELDS[self.sel];
        if ok && f == Field::Back {
            self.mode = Mode::Paint;
            return;
        }
        if ok && Self::is_text(f) {
            self.edit = Some(self.field_text(f).1);
            return;
        }
        let d = inp.p_right as i32 - inp.p_left as i32 + if ok { 1 } else { 0 };
        if d == 0 {
            return;
        }
        cmds.push(Cmd::Sfx(Sfx::MenuMove));
        self.dirty = true;
        let c = &mut self.ch;
        let step = |v: &mut u32, by: i32, lo: u32, hi: u32| {
            *v = (*v as i32 + by).clamp(lo as i32, hi as i32) as u32;
        };
        let cycle = |list: &[&str], cur: &str, d: i32| {
            let i = list.iter().position(|x| *x == cur).unwrap_or(0) as i32;
            list[(i + d).rem_euclid(list.len() as i32) as usize].to_string()
        };
        match f {
            Field::Quota(i) => step(&mut c.quota[i], d, 1, 999),
            Field::Time(i) => step(&mut c.time[i], d * 10, 10, 990),
            Field::Music => c.music = cycle(chamber::MUSIC, &c.music, d),
            Field::Look => c.look = cycle(chamber::LOOKS, &c.look, d),
            Field::Dark => c.dark = !c.dark,
            Field::Bells => {
                let cur: Vec<&str> = c.bells.iter().map(|s| s.as_str()).collect();
                let i = BELLS.iter().position(|b| *b == cur.as_slice()).unwrap_or(0) as i32;
                let next = BELLS[(i + d).rem_euclid(BELLS.len() as i32) as usize];
                c.bells = next.iter().map(|s| s.to_string()).collect();
            }
            Field::BellEvery => step(&mut c.bell_every, d, 5, 300),
            Field::GravityTime => step(&mut c.gravity_time, d, 1, 30),
            Field::StaticMax => step(&mut c.static_max, d * 10, 10, 2000),
            Field::StaticFast => step(&mut c.static_fast, d * 5, 0, 600),
            Field::Transcode => step(&mut c.transcode, d * 5, 5, 300),
            Field::ForkEvery => step(&mut c.fork_every, d, 1, 60),
            Field::ForkMax => step(&mut c.fork_max, d, 0, 99),
            Field::Width => {
                let w = (c.w as i32 + d * 2).max(0) as usize;
                let h = c.h;
                self.resize(w, h);
            }
            Field::Height => {
                let h = (c.h as i32 + d * 2).max(0) as usize;
                let w = c.w;
                self.resize(w, h);
            }
            _ => {}
        }
    }

    fn typing_keys(&mut self, keys: &[u32], cmds: &mut Vec<Cmd>) {
        let f = FIELDS[self.sel];
        let max = if f == Field::Name {
            chamber::NAME_MAX
        } else if matches!(f, Field::Tip(_)) {
            38
        } else {
            chamber::LINE_MAX
        };
        let Some(buf) = self.edit.as_mut() else {
            return;
        };
        let mut done = None;
        for &k in keys {
            match k {
                K_RETURN | K_ENTER => done = Some(true),
                K_ESC => done = Some(false),
                K_BACKSPACE => {
                    buf.pop();
                }
                0x20..=0x7e => {
                    let ch = (k as u8 as char).to_ascii_uppercase();
                    if buf.len() < max
                        && (ch.is_ascii_alphanumeric() || " .,:;!?-+'()#/".contains(ch))
                    {
                        buf.push(ch);
                        cmds.push(Cmd::Sfx(Sfx::Paint));
                    }
                }
                _ => {}
            }
        }
        if let Some(keep) = done {
            let text = self.edit.take().unwrap_or_default();
            if keep {
                let text = text.trim().to_string();
                let set = |v: &mut Vec<String>, i: usize, t: String| {
                    while v.len() <= i {
                        v.push(String::new());
                    }
                    v[i] = t;
                    while v.last().is_some_and(|l| l.is_empty()) {
                        v.pop();
                    }
                };
                let c = &mut self.ch;
                match f {
                    Field::Name => c.name = text,
                    Field::Echo(i) => set(&mut c.echo, i, text),
                    Field::Static(i) => set(&mut c.static_says, i, text),
                    Field::Tip(i) => set(&mut c.tip, i, text),
                    _ => {}
                }
                self.dirty = true;
            }
        }
    }

    fn draw_map(&self, fb: &mut Fb, t: u32) {
        let (ox, oy) = self.origin();
        let k = self.tile_px();
        if self.zoom {
            fb.frame(
                ox - 2,
                oy - 2,
                self.ch.w as i32 * k + 4,
                self.ch.h as i32 * k + 4,
                DGREY,
            );
            super::screens::minimap(fb, &self.ch, ox, oy, k);
            if t % 20 < 14 {
                fb.frame(
                    ox + self.cx * k - 1,
                    oy + self.cy * k - 1,
                    k + 2,
                    k + 2,
                    WHITE,
                );
            }
            return;
        }
        let look = tiles::look(&self.ch.look);
        let ctx = Ctx {
            look: &look,
            t,
            exit_open: true,
            trans: TransState::Dormant,
            ring: 0,
        };
        let x0 = ((-ox) / T).max(0);
        let y0 = ((TOP - oy) / T).max(0);
        let x1 = ((W - ox) / T + 1).min(self.ch.w as i32 - 1);
        let y1 = ((H - BOTTOM - oy) / T + 1).min(self.ch.h as i32 - 1);
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                let ch = self.ch.at(cx as usize, cy as usize);
                let (px, py) = (ox + cx * T, oy + cy * T);
                match ch {
                    b'_' => tiles::gate_open(fb, px, py),
                    b'P' => {
                        crate::hero::tiny(fb, px + 8, py + 15, crate::hero::Tiny::Stand, 1, t, 3)
                    }
                    _ => {
                        let c = kind_of(ch);
                        tiles::thing(fb, c, px, py, cx, cy, &ctx);
                        if c.k == K::Pipe {
                            fb.text(px + 5, py + 4, &(ch as char).to_string(), WHITE);
                        }
                        if matches!(ch, b'Q' | b'D') {
                            fb.text(px + 9, py, "Z", LBLUE);
                        }
                    }
                }
            }
        }
        // The cursor: a blinking frame with the brush inside it.
        let (px, py) = (ox + self.cx * T, oy + self.cy * T);
        let c = if t % 16 < 8 { WHITE } else { YELLOW };
        fb.frame(px - 1, py - 1, T + 2, T + 2, c);
        fb.frame(px, py, T, T, BLACK);
    }

    fn draw_bar(&self, fb: &mut Fb, t: u32) {
        fb.rect(0, 0, W, TOP, BLACK);
        fb.hline(0, W - 1, TOP - 1, DGREY);
        // The brush.
        let c = self.brush_char();
        fb.rect(1, 0, 16, 16, BLACK);
        let look = tiles::look(&self.ch.look);
        let ctx = Ctx {
            look: &look,
            t,
            exit_open: true,
            trans: TransState::Dormant,
            ring: 0,
        };
        match c {
            b'P' => crate::hero::tiny(fb, 9, 15, crate::hero::Tiny::Stand, 1, t, 3),
            b'_' => tiles::gate_open(fb, 1, 0),
            _ => tiles::thing(fb, kind_of(c), 1, 0, 0, 0, &ctx),
        }
        fb.text(20, 4, chamber::tile_name(c), YELLOW);
        let pos = format!("{},{}", self.cx, self.cy);
        fb.text(W - 4 - text_w(&pos), 4, &pos, GREY);
        let size = format!("{}X{}", self.ch.w, self.ch.h);
        let sx = W - 12 - text_w(&pos) - text_w(&size);
        fb.text(sx, 4, &size, CYAN);
        let nx = 24 + text_w(chamber::tile_name(c)) + 12;
        let room = ((sx - 8 - nx) / 8).max(0) as usize;
        let name: String = self.ch.name.chars().take(room).collect();
        fb.text(nx, 4, &name, if self.dirty { LRED } else { WHITE });
        // The line at the bottom.
        fb.rect(0, H - BOTTOM, W, BOTTOM, BLACK);
        fb.hline(0, W - 1, H - BOTTOM, DGREY);
        if let Some((m, c, _)) = &self.msg {
            fb.text_center(H - 8, m, *c);
        } else {
            fb.text_center(H - 8, "F1 HELP  F2 SAVE  F5 TRY  ESC MENU", GREY);
        }
    }

    fn panel(fb: &mut Fb, y: i32, h: i32, title: &str, c: u8) {
        const DIM: [u8; 16] = [0, 12, 9, 6, 6, 9, 0, 8, 9, 0, 2, 0, 11, 5, 6, 11];
        fb.remap(0, TOP, W, H - TOP - BOTTOM, &DIM);
        fb.remap(0, TOP, W, H - TOP - BOTTOM, &DIM);
        fb.rect(16, y, W - 32, h, BLACK);
        fb.frame(16, y, W - 32, h, c);
        fb.frame(17, y + 1, W - 34, h - 2, DGREY);
        fb.text_center_sh(y + 5, title, WHITE, c);
    }

    pub fn draw(&self, fb: &mut Fb, t: u32) {
        fb.clear(BLACK);
        if self.mode == Mode::New {
            self.draw_new(fb, t);
            return;
        }
        self.draw_map(fb, t);
        self.draw_bar(fb, t);
        match self.mode {
            Mode::Menu => {
                Self::panel(fb, 34, 128, "THE EDITOR", BLUE);
                for (i, m) in MENU.iter().enumerate() {
                    let y = 52 + i as i32 * 13;
                    let sel = self.sel == i;
                    if sel {
                        fb.rect(40, y - 2, W - 80, 11, BLUE);
                    }
                    fb.text_center(y, m, if sel { YELLOW } else { LGREY });
                }
            }
            Mode::Help => {
                Self::panel(fb, 20, 168, "HOW TO BUILD", GREEN);
                let lines = [
                    ("ARROWS, PAD", "MOVE THE CURSOR"),
                    ("FIRE, SPACE", "PAINT; HOLD, MOVE"),
                    ("SHIFT, TAB", "NEXT TILE"),
                    ("1 2 3 4 5", "DIRT EMPTY ROCK"),
                    ("", "WALL BLOCK"),
                    ("6 7 8 9 0", "BIT ORPHAN DAEMON"),
                    ("", "START EXIT"),
                    ("MOUSE", "LEFT PAINTS, RIGHT"),
                    ("", "CLEARS, WHEEL TILE"),
                    ("BACKSPACE, U", "CLEAR, UNDO"),
                    ("F2 F3 F4", "SAVE, SET, CHECK"),
                    ("F5 F6", "TRY IT, ZOOM"),
                    ("ESC, START", "THE EDITOR MENU"),
                ];
                for (i, (a, b)) in lines.iter().enumerate() {
                    let y = 34 + i as i32 * 10;
                    fb.text(26, y, a, YELLOW);
                    fb.text(152, y, b, LGREY);
                }
                fb.text_center(176, "ONE START, ONE EXIT, BEDROCK EDGE", CYAN);
            }
            Mode::Check => {
                let ok = self.problems.is_empty();
                Self::panel(
                    fb,
                    40,
                    120,
                    if ok { "READY TO PLAY" } else { "NOT READY YET" },
                    if ok { GREEN } else { RED },
                );
                if ok {
                    let (bits, _) = self.ch.reachable();
                    fb.text_center(70, "ONE START, ONE EXIT, IN LIMITS.", LGREEN);
                    fb.text_center(
                        84,
                        &format!("{bits} BITS IN REACH FOR {} WANTED", self.ch.quota[1]),
                        LGREY,
                    );
                    fb.text_center(98, "F5 TRIES IT OUT, F2 SAVES IT.", LGREY);
                } else {
                    for (i, p) in self.problems.iter().take(8).enumerate() {
                        let s: String = p.chars().take(34).collect();
                        fb.text_center(62 + i as i32 * 11, &s, LRED);
                    }
                }
                fb.text_center(148, "PRESS FIRE", WHITE);
            }
            Mode::Props => self.draw_props(fb, t),
            _ => {}
        }
        if self.mouse.2 && self.mode == Mode::Paint {
            let (x, y) = (self.mouse.0, self.mouse.1);
            for k in 0..6 {
                fb.hline(x, x + 5 - k, y + k, if k == 0 { WHITE } else { YELLOW });
            }
            fb.line(x + 1, y + 1, x + 6, y + 6, WHITE);
        }
    }

    fn draw_props(&self, fb: &mut Fb, t: u32) {
        Self::panel(fb, 18, 172, "PROPERTIES", PURPLE);
        for (row, k) in (self.field_top..FIELDS.len()).take(14).enumerate() {
            let f = FIELDS[k];
            let (label, mut value) = self.field_text(f);
            let y = 32 + row as i32 * 10;
            let sel = self.sel == k;
            if sel {
                fb.rect(20, y - 1, W - 40, 9, BLUE);
                if let Some(buf) = &self.edit {
                    value = buf.clone();
                    if t % 16 < 8 {
                        value.push('_');
                    }
                }
            }
            fb.text(24, y, &label, if sel { YELLOW } else { LGREY });
            let room = ((W - 48 - text_w(&label) - 8) / 8).max(0) as usize;
            let v: String = if value.len() > room {
                value.chars().skip(value.len() - room).collect()
            } else {
                value
            };
            let col = if matches!(f, Field::Echo(_)) {
                LGREEN
            } else if matches!(f, Field::Static(_)) {
                LRED
            } else {
                WHITE
            };
            fb.text(W - 24 - text_w(&v), y, &v, col);
        }
        let hint = if self.edit.is_some() {
            "TYPE, ENTER KEEPS, ESC DROPS"
        } else if Self::is_text(FIELDS[self.sel]) {
            "FIRE TO TYPE   ESC BACK"
        } else {
            "LEFT AND RIGHT CHANGE   ESC BACK"
        };
        fb.text_center(176, hint, CYAN);
    }

    fn draw_new(&self, fb: &mut Fb, t: u32) {
        super::screens::raster_bar(fb, 8, &RAMP_BLUE);
        fb.text_big_center(18, "CHAMBER EDITOR", 2, WHITE, Some(BLUE));
        let from = if self.new_from == 0 {
            "EMPTY".to_string()
        } else {
            format!("CHAMBER {}", self.new_from)
        };
        let items = [
            format!("WIDTH   {:>3}", self.new_w),
            format!("HEIGHT  {:>3}", self.new_h),
            format!("START FROM  {from}"),
            "MAKE IT".to_string(),
            "BACK".to_string(),
        ];
        for (i, s) in items.iter().enumerate() {
            let y = 48 + i as i32 * 13;
            let sel = self.new_sel == i;
            if sel {
                fb.rect(60, y - 2, W - 120, 11, BLUE);
                fb.char(66, y, '>', YELLOW);
            }
            fb.text_center(y, s, if sel { YELLOW } else { LGREY });
        }
        // A preview of the size against a screen.
        let (w, h) = if self.new_from > 0 {
            let c = chamber::builtin(self.new_from - 1);
            (c.w, c.h)
        } else {
            (self.new_w, self.new_h)
        };
        let k = if w <= 150 && h <= 29 { 2 } else { 1 };
        let (pw, ph) = (w as i32 * k, h as i32 * k);
        let (px, py) = ((W - pw) / 2, 120 + (60 - ph) / 2);
        if self.new_from > 0 {
            super::screens::minimap(fb, &chamber::builtin(self.new_from - 1), px, py, k);
        } else {
            fb.rect(px, py, pw, ph, BROWN);
            fb.frame(px, py, pw, ph, GREY);
        }
        // One screen is 20 by 11.5 tiles.
        fb.frame(
            px,
            py,
            20 * k,
            12 * k,
            if t % 20 < 10 { YELLOW } else { ORANGE },
        );
        fb.text_center(184, "THE YELLOW BOX IS ONE SCREEN", DGREY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(e: &mut Editor, inp: Input, k: &[u32]) -> Action {
        let mut cmds = Vec::new();
        e.update(&inp, k, &Mouse::default(), &mut cmds)
    }

    #[test]
    fn a_new_chamber_can_be_painted_checked_and_saved_and_loaded_again() {
        let dir = std::env::temp_dir().join(format!("nirux-iii-editor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut e = Editor::new();
        // Make a 20 by 12 chamber.
        for _ in 0..10 {
            keys(
                &mut e,
                Input {
                    p_left: true,
                    ..Default::default()
                },
                &[],
            );
        }
        keys(
            &mut e,
            Input {
                p_down: true,
                ..Default::default()
            },
            &[],
        );
        for _ in 0..5 {
            keys(
                &mut e,
                Input {
                    p_left: true,
                    ..Default::default()
                },
                &[],
            );
        }
        keys(
            &mut e,
            Input {
                p_down: true,
                ..Default::default()
            },
            &[],
        );
        keys(
            &mut e,
            Input {
                p_down: true,
                ..Default::default()
            },
            &[],
        );
        keys(
            &mut e,
            Input {
                p_fire: true,
                ..Default::default()
            },
            &[],
        );
        assert_eq!(e.mode, Mode::Paint);
        assert_eq!((e.ch.w, e.ch.h), (20, 12));
        // No bits yet: the check fails on the quota.
        keys(&mut e, Input::default(), &[K_F4]);
        assert_eq!(e.mode, Mode::Check);
        assert!(e.problems.iter().any(|p| p.contains("QUOTA")));
        keys(
            &mut e,
            Input {
                p_fire: true,
                ..Default::default()
            },
            &[],
        );
        // Paint twelve bits along row 3 with key 6 (bits).
        keys(&mut e, Input::default(), &[0x36]);
        assert_eq!(e.brush_char(), b'*');
        e.cx = 2;
        e.cy = 3;
        for _ in 0..12 {
            keys(
                &mut e,
                Input {
                    fire: true,
                    p_right: true,
                    ..Default::default()
                },
                &[],
            );
        }
        keys(&mut e, Input::default(), &[]);
        assert_eq!(e.ch.map.iter().filter(|&&c| c == b'*').count(), 12);
        // A second start moves the first.
        keys(&mut e, Input::default(), &[0x39]);
        keys(
            &mut e,
            Input {
                fire: true,
                ..Default::default()
            },
            &[],
        );
        assert_eq!(e.ch.map.iter().filter(|&&c| c == b'P').count(), 1);
        keys(&mut e, Input::default(), &[]);
        // Undo takes the start back.
        keys(&mut e, Input::default(), &[0x75]);
        assert_eq!(e.ch.at(1, 1), b'P');
        assert!(matches!(
            keys(&mut e, Input::default(), &[K_F5]),
            Action::Test(_)
        ));
        // The name, typed.
        e.mode = Mode::Props;
        e.sel = 0;
        keys(
            &mut e,
            Input {
                p_fire: true,
                ..Default::default()
            },
            &[],
        );
        assert!(e.typing());
        let mut k: Vec<u32> = std::iter::repeat_n(K_BACKSPACE, 20).collect();
        k.extend("deep test".bytes().map(|b| b as u32));
        k.push(K_RETURN);
        keys(&mut e, Input::default(), &k);
        assert_eq!(e.ch.name, "DEEP TEST");
        // Save it into a private folder and read it back.
        e.path = Some(dir.join("deep-test.txt"));
        std::fs::create_dir_all(&dir).unwrap();
        e.save().unwrap();
        let back =
            Chamber::parse(&std::fs::read_to_string(dir.join("deep-test.txt")).unwrap()).unwrap();
        assert_eq!(back, e.ch);
        assert!(back.validate().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resizing_keeps_the_tiles_and_the_bedrock_edge() {
        let mut e = Editor::new();
        e.open(chamber::builtin(0), None);
        e.resize(30, 14);
        assert_eq!((e.ch.w, e.ch.h), (30, 14));
        assert_eq!(e.ch.at(1, 1), b'P');
        assert!(e.ch.validate().iter().all(|p| !p.contains("EDGE")));
        e.resize(500, 500);
        assert_eq!((e.ch.w, e.ch.h), (MAX_W, MAX_H));
    }
}
