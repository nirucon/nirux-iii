//! Playing one chamber: the simulation stepped every sixth frame from the
//! controls (or from a recording), drawn every frame with things sliding
//! between their cells, a camera that follows NIRUX smoothly, particles,
//! the status line and, in the dark chambers, the visor's light.
use super::chamber::Chamber;
use super::common::{hash, Fx, Out, Stats};
use super::sim::{Act, Cmd, Death, Ev, Sim, TransState, DX, DY, K, TICK_FRAMES};
use super::tiles::{self, Ctx, Look, T};
use crate::config::Difficulty;
use crate::fb::{text_w, Fb, H, W};
use crate::hero::{self, Tiny};
use crate::input::Input;
use crate::palette::*;
use crate::sfx::Sfx;

pub const HUD: i32 = 16;
const VIEW_H: i32 = H - HUD;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    Cleared,
    /// NIRUX was lost; a piece of the scarf burns.
    Lost,
}

/// Points for a bit, for one past the quota, and for each second left.
pub const BIT_PTS: u32 = 50;
pub const EXTRA_PTS: u32 = 150;
pub const SECOND_PTS: u32 = 20;

pub struct Play {
    pub ch: Chamber,
    pub sim: Sim,
    look: Look,
    /// Frames into the current tick.
    sub: u32,
    pub t: u32,
    cam: (f32, f32),
    fx: Fx,
    /// A direction pressed since the last tick, so a short tap still moves.
    pending: Option<u8>,
    /// Frames since NIRUX was lost or the shard taken.
    end_t: u32,
    /// Frames the bells keep swinging.
    ring: u32,
    /// The commands of a recording, played instead of the controls.
    script: Option<Vec<Cmd>>,
    pub chamber_no: usize,
    /// The commands given so far (for recording a run).
    pub log: Vec<Cmd>,
    flash: u8,
    msg: Option<(String, u8, u32)>,
}

impl Play {
    pub fn new(ch: Chamber, diff: Difficulty, chamber_no: usize) -> Play {
        let sim = Sim::new(&ch, diff);
        let look = tiles::look(&ch.look);
        let mut p = Play {
            sim,
            look,
            sub: 0,
            t: 0,
            cam: (0.0, 0.0),
            fx: Fx::new(0xC64 + chamber_no as u32),
            pending: None,
            end_t: 0,
            ring: 0,
            script: None,
            chamber_no,
            log: Vec::new(),
            flash: 0,
            msg: None,
            ch,
        };
        p.cam = p.cam_target();
        p
    }

    /// Play a recording instead of the controls (the attract mode, --snap).
    pub fn with_script(mut self, cmds: Vec<Cmd>) -> Play {
        self.script = Some(cmds);
        self
    }

    fn player_px(&self) -> (f32, f32) {
        let s = &self.sim;
        let (mut x, mut y) = ((s.px * T) as f32, (s.py * T) as f32);
        if let Some(i) = s.idx(s.px, s.py) {
            let m = s.moved[i];
            if m > 0 && s.c[i].k == K::Player {
                let k = 1.0 - self.frac();
                x -= DX[(m - 1) as usize] as f32 * T as f32 * k;
                y -= DY[(m - 1) as usize] as f32 * T as f32 * k;
            }
        }
        (x, y)
    }

    fn frac(&self) -> f32 {
        (self.sub as f32 + 1.0) / TICK_FRAMES as f32
    }

    fn cam_target(&self) -> (f32, f32) {
        let (px, py) = self.player_px();
        let (ww, wh) = ((self.sim.w * T) as f32, (self.sim.h * T) as f32);
        let fit = |p: f32, world: f32, view: f32| {
            if world <= view {
                (world - view) / 2.0
            } else {
                (p + T as f32 / 2.0 - view / 2.0).clamp(0.0, world - view)
            }
        };
        (fit(px, ww, W as f32), fit(py, wh, VIEW_H as f32))
    }

    /// The command for this tick from the controls: a direction (the one
    /// pressed last wins), with fire or jump held to reach without moving.
    fn command(&mut self, inp: &Input) -> Cmd {
        let held = if inp.up {
            Some(0)
        } else if inp.down {
            Some(2)
        } else if inp.left {
            Some(3)
        } else if inp.right {
            Some(1)
        } else {
            None
        };
        let dir = self.pending.take().or(held);
        let grab = inp.fire || inp.jump || inp.special;
        match dir {
            Some(d) if grab => Cmd::grab(d),
            Some(d) => Cmd::go(d),
            None => Cmd::NONE,
        }
    }

    pub fn update(&mut self, inp: &Input, st: &mut Stats, out: &mut Out) -> Outcome {
        self.t += 1;
        self.fx.update();
        self.flash = self.flash.saturating_sub(1);
        self.ring = self.ring.saturating_sub(1);
        if let Some(m) = self.msg.as_mut() {
            m.2 = m.2.saturating_sub(1);
            if m.2 == 0 {
                self.msg = None;
            }
        }
        if inp.p_up {
            self.pending = Some(0);
        } else if inp.p_down {
            self.pending = Some(2);
        } else if inp.p_left {
            self.pending = Some(3);
        } else if inp.p_right {
            self.pending = Some(1);
        }
        if !self.sim.alive || self.sim.done {
            self.end_t += 1;
            // The chamber goes on around a lost hero for a moment.
            if !self.sim.done {
                self.sub += 1;
                if self.sub >= TICK_FRAMES {
                    self.sub = 0;
                    self.sim.step(Cmd::NONE);
                    self.events(st, out);
                }
            }
            let wait = if self.sim.done { 70 } else { 110 };
            if self.end_t > wait {
                return if self.sim.done {
                    Outcome::Cleared
                } else {
                    Outcome::Lost
                };
            }
        } else {
            self.sub += 1;
            if self.sub >= TICK_FRAMES {
                self.sub = 0;
                let cmd = match &self.script {
                    Some(s) => s.get(self.sim.tick as usize).copied().unwrap_or(Cmd::NONE),
                    None => self.command(inp),
                };
                self.log.push(cmd);
                let got = self.sim.got;
                self.sim.step(cmd);
                for k in got + 1..=self.sim.got {
                    let extra = k > self.sim.rules.quota;
                    st.bits += 1;
                    if st.add(if extra { EXTRA_PTS } else { BIT_PTS }) {
                        out.play(Sfx::ExtraLife);
                    }
                }
                self.events(st, out);
            }
        }
        let (tx, ty) = self.cam_target();
        let k = if self.t < 2 { 1.0 } else { 0.14 };
        self.cam.0 += (tx - self.cam.0) * k;
        self.cam.1 += (ty - self.cam.1) * k;
        Outcome::Playing
    }

    fn events(&mut self, st: &mut Stats, out: &mut Out) {
        let evs = std::mem::take(&mut self.sim.ev);
        let c = |x: i32| (x * T + T / 2) as f32;
        for e in &evs {
            match *e {
                Ev::Dig(x, y) => {
                    out.play(Sfx::Dig);
                    let col = self.look.dirt[1 + (hash(x, y) % 2) as usize];
                    self.dust(c(x), c(y), col, 4);
                }
                Ev::Bit(x, y) => {
                    out.play(Sfx::Bit);
                    self.fx.sparks(c(x), c(y), 6, -1.57);
                    let extra = self.sim.got > self.sim.rules.quota;
                    self.fx.text(
                        c(x),
                        c(y) - 6.0,
                        format!("{}", if extra { EXTRA_PTS } else { BIT_PTS }),
                        if extra { YELLOW } else { LGREEN },
                    );
                }
                Ev::Land(x, y, k) => {
                    if self.near_view(x, y) {
                        out.play(if k == K::Bit { Sfx::Tink } else { Sfx::Thud });
                        if k == K::Block {
                            self.dust(c(x), (y * T + T) as f32, GREY, 3);
                        }
                    }
                }
                Ev::Boom(x, y, into) => {
                    out.play(if into == K::Bit {
                        Sfx::ExplodeBig
                    } else {
                        Sfx::ExplodeSmall
                    });
                    self.fx.explode(c(x), c(y), 2.2);
                    self.fx.shake = self.fx.shake.max(3.0);
                }
                Ev::Push(_, _) => out.play(Sfx::Push),
                Ev::Pipe(x, y) => {
                    out.play(Sfx::Pipe);
                    self.fx.sparks(c(x), c(y), 10, 0.0);
                    if (x, y) == (self.sim.px, self.sim.py) {
                        self.cam = self.cam_target();
                    }
                }
                Ev::BellWarn => {
                    out.play(Sfx::Toll);
                    self.ring = 30;
                }
                Ev::Bell => {
                    out.play(Sfx::Bell);
                    self.ring = 70;
                    self.flash = 6;
                }
                Ev::Gates => out.play(Sfx::Gates),
                Ev::Gravity(up) => {
                    if up {
                        self.say("GRAVITY TURNS", PURPLE, 60);
                    }
                }
                Ev::ExitOpen => {
                    out.play(Sfx::ExitOpen);
                    self.flash = 8;
                    self.say("THE SHARD IS FREE: TO THE EXIT", LGREEN, 150);
                }
                Ev::Split(x, y) => {
                    if self.near_view(x, y) {
                        out.play(Sfx::Split);
                    }
                }
                Ev::StaticBits => {
                    out.play(Sfx::StaticBits);
                    self.flash = 5;
                    self.say("THE STATIC BREAKS INTO BITS", LGREEN, 120);
                }
                Ev::StaticBlocks => {
                    out.play(Sfx::StaticBlocks);
                    self.say("THE STATIC DIES INTO DEAD BLOCKS", GREY, 120);
                }
                Ev::Trans(x, y) => {
                    out.play(Sfx::Transcode);
                    self.fx.sparks(c(x), c(y), 5, 1.57);
                }
                Ev::TimeWarn => out.play(Sfx::TimeTick),
                Ev::Died(how) => {
                    out.play(Sfx::PlayerDie);
                    st.deaths_this_level += 1;
                    self.say(
                        match how {
                            Death::Time => "OUT OF TIME",
                            Death::Crushed => "CRUSHED",
                            Death::Blast => "CAUGHT IN THE BLAST",
                        },
                        LRED,
                        200,
                    );
                    if how == Death::Time {
                        let (x, y) = self.player_px();
                        self.fx.explode(x + 8.0, y + 8.0, 1.5);
                    }
                }
                Ev::Cleared => {
                    out.play(Sfx::Shard);
                    self.flash = 10;
                }
            }
        }
        self.sim.ev = evs;
    }

    fn say(&mut self, s: &str, c: u8, frames: u32) {
        self.msg = Some((s.to_string(), c, frames));
    }

    fn dust(&mut self, x: f32, y: f32, c: u8, n: usize) {
        for _ in 0..n {
            let (vx, vy) = (self.fx.rng.s() * 1.0, -self.fx.rng.range(0.2, 1.2));
            let life = self.fx.rng.range(10.0, 22.0) as u16;
            self.fx.p.push(super::common::Part {
                x: x + self.fx.rng.s() * 5.0,
                y: y + self.fx.rng.s() * 5.0,
                vx,
                vy,
                life: 0,
                max: life,
                kind: super::common::Pk::Debris,
                c,
                r: 0.0,
            });
        }
    }

    fn near_view(&self, x: i32, y: i32) -> bool {
        let (cx, cy) = (x * T - self.cam.0 as i32, y * T - self.cam.1 as i32);
        (-64..W + 64).contains(&cx) && (-64..VIEW_H + 64).contains(&cy)
    }

    /// How far through the chamber: bits taken of the quota.
    pub fn progress(&self) -> f32 {
        (self.sim.got as f32 / self.sim.rules.quota.max(1) as f32).min(1.0)
    }

    pub fn draw(&self, fb: &mut Fb, st: &Stats, hi: u32) {
        fb.clear(BLACK);
        let (sx, sy) = self.fx.offset(self.t);
        let ox = -(self.cam.0.round() as i32) + sx;
        let oy = HUD - (self.cam.1.round() as i32) + sy;
        let s = &self.sim;
        let ctx = Ctx {
            look: &self.look,
            t: self.t,
            exit_open: s.exit_open,
            trans: s.trans,
            ring: self.ring,
        };
        let x0 = ((-ox) / T - 1).max(0);
        let y0 = ((HUD - oy) / T - 1).max(0);
        let x1 = ((W - ox) / T + 1).min(s.w - 1);
        let y1 = ((H - oy) / T + 1).min(s.h - 1);
        let f = self.frac();
        // The floor: dirt, open gate rails, and the static things.
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                let i = (cy * s.w + cx) as usize;
                let c = s.c[i];
                let (px, py) = (ox + cx * T, oy + cy * T);
                if s.gate[i] != 0 && c.k != K::Gate {
                    tiles::gate_open(fb, px, py);
                }
                match c.k {
                    K::Block | K::Bit | K::Orphan | K::Daemon | K::Fork | K::Player => {}
                    _ => tiles::thing(fb, c, px, py, cx, cy, &ctx),
                }
            }
        }
        // The things that move, each on its way from the cell it left.
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                let i = (cy * s.w + cx) as usize;
                let c = s.c[i];
                if !matches!(c.k, K::Block | K::Bit | K::Orphan | K::Daemon | K::Fork) {
                    continue;
                }
                let (mut px, mut py) = (ox + cx * T, oy + cy * T);
                let m = s.moved[i];
                if m > 0 {
                    let k = 1.0 - f;
                    px -= (DX[(m - 1) as usize] as f32 * T as f32 * k).round() as i32;
                    py -= (DY[(m - 1) as usize] as f32 * T as f32 * k).round() as i32;
                }
                tiles::thing(fb, c, px, py, cx, cy, &ctx);
            }
        }
        if s.alive && !(s.done && self.end_t > 30) {
            let (hx, hy) = self.player_px();
            let (hx, hy) = (hx as i32 + ox + 8, hy as i32 + oy + 15);
            let ph = (self.sub as f32 + 1.0) / TICK_FRAMES as f32;
            let pose = if s.done {
                Tiny::Cheer
            } else {
                match s.act {
                    Act::Walk(_) => Tiny::Walk(ph * 0.5 + (s.tick % 2) as f32 * 0.5),
                    Act::Dig(d) | Act::Grab(d) => Tiny::Dig(
                        match d {
                            0 => 0,
                            2 => 2,
                            _ => 1,
                        },
                        ph,
                    ),
                    Act::Push(_) => Tiny::Push(ph * 0.5 + (s.tick % 2) as f32 * 0.5),
                    _ => Tiny::Stand,
                }
            };
            let flicker = s.act == Act::Pipe && self.sub < 3;
            if !flicker {
                hero::tiny(
                    fb,
                    hx,
                    hy,
                    pose,
                    s.facing,
                    self.t,
                    st.lives.clamp(0, 3) as u8,
                );
            }
        }
        self.fx.draw(fb, ox, oy);
        if self.ch.dark {
            self.visor_light(fb, ox, oy);
        }
        if self.flash > 0 {
            let map: [u8; 16] = [11, 1, 10, 1, 14, 13, 14, 1, 7, 8, 1, 12, 15, 1, 3, 1];
            fb.remap(0, HUD, W, VIEW_H, &map);
        }
        self.hud(fb, st, hi);
        if let Some((m, c, left)) = &self.msg {
            if *left > 0 && (*left > 30 || self.t % 6 < 4) {
                let w = text_w(m);
                fb.rect((W - w) / 2 - 4, H - 22, w + 8, 12, BLACK);
                fb.text_center_sh(H - 20, m, *c, DGREY);
            }
        }
    }

    /// Only the visor lights a dark chamber: a ring of light round NIRUX,
    /// dithered at its edge. The open exit shines through the dark.
    fn visor_light(&self, fb: &mut Fb, ox: i32, oy: i32) {
        let (hx, hy) = self.player_px();
        let (cx, cy) = (hx + 8.0 + ox as f32, hy + 6.0 + oy as f32);
        let lost = !self.sim.alive;
        let r = if lost {
            (68.0 - self.end_t as f32 * 0.6).max(0.0)
        } else {
            62.0 + (self.t as f32 * 0.07).sin() * 2.0
        };
        let (r_in, r_out) = (r - 16.0, r);
        const DIM: [u8; 16] = [0, 12, 9, 6, 6, 9, 0, 8, 9, 0, 2, 0, 11, 5, 6, 11];
        const BAYER: [[f32; 4]; 4] = [
            [0.03, 0.53, 0.16, 0.66],
            [0.78, 0.28, 0.91, 0.41],
            [0.22, 0.72, 0.09, 0.59],
            [0.97, 0.47, 0.84, 0.34],
        ];
        for y in HUD..H {
            let dy = y as f32 - cy;
            for x in 0..W {
                let dx = x as f32 - cx;
                let d = (dx * dx + dy * dy).sqrt();
                if d <= r_in {
                    continue;
                }
                let i = (y * W + x) as usize;
                if d >= r_out {
                    fb.px[i] = BLACK;
                } else {
                    let k = (d - r_in) / (r_out - r_in);
                    let th = BAYER[(y & 3) as usize][(x & 3) as usize];
                    fb.px[i] = if k > th {
                        if k * 0.7 > th {
                            BLACK
                        } else {
                            DIM[(fb.px[i] & 15) as usize]
                        }
                    } else {
                        fb.px[i]
                    };
                }
            }
        }
        // The open exit, and every bell, can be seen from anywhere.
        let s = &self.sim;
        for (i, c) in s.c.iter().enumerate() {
            let (x, y) = (i as i32 % s.w, i as i32 / s.w);
            let (px, py) = (ox + x * T, oy + y * T);
            if px < -T || py < HUD - T || px > W || py > H {
                continue;
            }
            if c.k == K::Exit && s.exit_open {
                tiles::exit(fb, px, py, true, self.t);
            }
        }
    }

    fn hud(&self, fb: &mut Fb, st: &Stats, hi: u32) {
        let s = &self.sim;
        let t = self.t;
        fb.rect(0, 0, W, HUD, BLACK);
        fb.hline(0, W - 1, HUD - 1, if s.exit_open { GREEN } else { BLUE });
        fb.hline(0, W - 1, HUD - 2, DGREY);
        // Bits: a crystal and the count against the quota.
        tiles::bit(fb, -1, -2, 0, 0, t);
        if s.exit_open {
            let c = if t % 20 < 10 { LGREEN } else { WHITE };
            fb.text(15, 4, &format!("{:02} EXIT", s.got.min(99)), c);
        } else {
            fb.text(15, 4, &format!("{:02}", s.got.min(99)), WHITE);
            fb.text(31, 4, &format!("/{:02}", s.rules.quota.min(99)), GREY);
        }
        // Time.
        let secs = s.seconds_left();
        let low = secs <= 10 && s.alive && !s.done;
        let tc = if low && t % 30 < 15 { LRED } else { YELLOW };
        fb.text(86, 4, "T", ORANGE);
        fb.text(96, 4, &format!("{secs:03}"), tc);
        // Score and the best.
        fb.text(132, 4, &format!("{:07}", st.score), WHITE);
        fb.text(192, 4, &format!("{:07}", hi.max(st.score)), DGREY);
        // The scarf: a red piece for every life left.
        let n = st.lives.clamp(0, 9);
        for i in 0..n {
            let x = 252 + i * 7;
            let c = if n == 1 && t % 20 < 10 { WHITE } else { LRED };
            fb.rect(x, 5, 5, 4, c);
            fb.hline(x, x + 4, 5, RED);
            fb.set(x + 4, 8, BROWN);
        }
        if n == 0 {
            fb.text(252, 4, "-", DGREY);
        }
        // The chamber's number at the far right.
        let label = if self.chamber_no > 0 {
            format!("{:02}", self.chamber_no)
        } else {
            "**".to_string()
        };
        fb.text(W - 18, 4, &label, CYAN);
        if s.rules.bell_every > 0 && self.ring > 0 && t % 10 < 6 {
            fb.text(W - 30, 4, "*", YELLOW);
        }
        if s.gravity < 0 {
            fb.text(118, 4, "^", if t % 10 < 5 { PURPLE } else { LRED });
        }
        if matches!(s.trans, TransState::Active(_)) && t % 30 < 20 {
            fb.set(124, 12, CYAN);
            fb.set(125, 12, CYAN);
        }
    }

    /// Seconds left, for the bonus.
    pub fn seconds_left(&self) -> u32 {
        self.sim.seconds_left()
    }
}
