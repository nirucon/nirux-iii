//! The physics of Deep Storage: a deterministic grid simulation stepped ten
//! times a second. Every tick the grid is scanned from the top row down
//! (from the bottom up while gravity is reversed), left to right, and each
//! thing acts once where the scan finds it, the way the classic digging
//! games did it, so stacks fall apart and roll the way they should.
//!
//! Nothing here uses floats or the clock: the same chamber, difficulty and
//! commands always give the same game, which is what the recorded
//! solutions and their tests rely on.
use super::chamber::Chamber;
use crate::config::Difficulty;

/// Frames per tick at 60 frames a second.
pub const TICK_FRAMES: u32 = 6;
pub const TICKS_PER_SEC: u32 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
#[repr(u8)]
pub enum K {
    #[default]
    Empty,
    Dirt,
    /// Bedrock: nothing breaks it.
    Steel,
    /// A memory wall: explosions break it, and things roll off it.
    Brick,
    /// A dead memory block: falls and rolls.
    Block,
    /// A bit: falls, rolls, and NIRUX collects it.
    Bit,
    Exit,
    Player,
    /// A wandering process: keeps to its left, explodes.
    Orphan,
    /// Keeps to its right; crushed or blown up it leaves nine bits.
    Daemon,
    /// Splits now and then; crushed it leaves a bit.
    Fork,
    /// The Static: noise that spreads.
    Static,
    /// A transcoder wall: for a while, blocks falling through become bits
    /// and bits become blocks.
    Trans,
    /// A shut gate (the cron bells swap them).
    Gate,
    /// A pipe end; `d` is its number.
    Pipe,
    /// A cron bell on the wall.
    Bell,
    /// An explosion; `d` is its stage, `x` what it leaves (Empty or Bit).
    Boom,
}

/// Flags on a cell.
pub const FALL: u8 = 1;
const SCAN: u8 = 2;
pub const SLEEP: u8 = 4;
/// Bound to the cron bells: the bells wake it and put it to sleep.
pub const CRON: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub struct Cell {
    pub k: K,
    /// Direction (0 up, 1 right, 2 down, 3 left), pipe number or stage.
    pub d: u8,
    pub f: u8,
    /// What an explosion leaves.
    pub x: K,
}

impl Cell {
    pub fn new(k: K) -> Cell {
        Cell {
            k,
            ..Cell::default()
        }
    }
}

pub const DX: [i32; 4] = [0, 1, 0, -1];
pub const DY: [i32; 4] = [-1, 0, 1, 0];

/// What the player does this tick: a direction to move, or to reach into
/// without moving (action plus direction).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Cmd {
    pub dir: Option<u8>,
    pub grab: bool,
}

impl Cmd {
    pub const NONE: Cmd = Cmd {
        dir: None,
        grab: false,
    };
    pub fn go(d: u8) -> Cmd {
        Cmd {
            dir: Some(d),
            grab: false,
        }
    }
    pub fn grab(d: u8) -> Cmd {
        Cmd {
            dir: Some(d),
            grab: true,
        }
    }
    pub fn to_char(self) -> char {
        match (self.dir, self.grab) {
            (None, _) => '.',
            (Some(d), false) => b"URDL"[d as usize & 3] as char,
            (Some(d), true) => b"urdl"[d as usize & 3] as char,
        }
    }
    pub fn from_char(c: char) -> Option<Cmd> {
        Some(match c {
            '.' => Cmd::NONE,
            'U' => Cmd::go(0),
            'R' => Cmd::go(1),
            'D' => Cmd::go(2),
            'L' => Cmd::go(3),
            'u' => Cmd::grab(0),
            'r' => Cmd::grab(1),
            'd' => Cmd::grab(2),
            'l' => Cmd::grab(3),
            _ => return None,
        })
    }
}

/// Commands as text: each command's letter, with a count after it when it
/// repeats ("R4D2.10l").
pub fn encode(cmds: &[Cmd]) -> String {
    let mut s = String::new();
    let mut i = 0;
    while i < cmds.len() {
        let mut n = 1;
        while i + n < cmds.len() && cmds[i + n] == cmds[i] {
            n += 1;
        }
        s.push(cmds[i].to_char());
        if n > 1 {
            s += &n.to_string();
        }
        i += n;
    }
    s
}

pub fn decode(s: &str) -> Vec<Cmd> {
    let mut out = Vec::new();
    let mut cur: Option<Cmd> = None;
    let mut num = String::new();
    let flush = |out: &mut Vec<Cmd>, cur: Option<Cmd>, num: &mut String| {
        if let Some(c) = cur {
            let n = num.parse::<usize>().unwrap_or(1).max(1);
            out.extend(std::iter::repeat_n(c, n));
        }
        num.clear();
    };
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            num.push(ch);
        } else if let Some(c) = Cmd::from_char(ch) {
            flush(&mut out, cur, &mut num);
            cur = Some(c);
        }
    }
    flush(&mut out, cur, &mut num);
    out
}

/// Why NIRUX was lost.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Death {
    Crushed,
    Blast,
    Time,
}

/// What happened this tick, for the sound, the particles and the HUD.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ev {
    Dig(i32, i32),
    Bit(i32, i32),
    Land(i32, i32, K),
    Boom(i32, i32, K),
    Push(i32, i32),
    Pipe(i32, i32),
    BellWarn,
    Bell,
    Gates,
    Gravity(bool),
    ExitOpen,
    Split(i32, i32),
    StaticBits,
    StaticBlocks,
    Trans(i32, i32),
    Died(Death),
    Cleared,
    TimeWarn,
}

/// What NIRUX did this tick, for the animation.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub enum Act {
    #[default]
    Idle,
    Walk(u8),
    Dig(u8),
    Grab(u8),
    Push(u8),
    Pipe,
}

/// The rules of one chamber on one difficulty, in ticks.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rules {
    pub quota: u32,
    pub time: u32,
    /// Which ticks of every six the enemies move on (bit n for tick n).
    pub enemy_mask: u8,
    pub static_max: u32,
    pub static_fast: u32,
    pub trans_time: u32,
    pub bell_every: u32,
    pub swap: bool,
    pub gravity: bool,
    pub wake: bool,
    pub gravity_time: u32,
    pub fork_every: u32,
    pub fork_max: u32,
}

impl Rules {
    pub fn new(c: &Chamber, d: Difficulty) -> Rules {
        let s = TICKS_PER_SEC;
        let has = |b: &str| c.bells.iter().any(|x| x == b);
        Rules {
            quota: c.quota(d),
            time: c.time(d) * s,
            enemy_mask: match d {
                Difficulty::Easy => 0b010101,
                Difficulty::Normal => 0b011011,
                Difficulty::Hard => 0b111111,
            },
            static_max: c.static_max.max(1),
            static_fast: c.static_fast * s,
            trans_time: c.transcode * s,
            bell_every: if c.bells.is_empty() {
                0
            } else {
                c.bell_every.max(3) * s
            },
            swap: has("swap"),
            gravity: has("gravity"),
            wake: has("wake"),
            gravity_time: c.gravity_time.max(1) * s,
            fork_every: c.fork_every.max(1) * s,
            fork_max: c.fork_max,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum TransState {
    Dormant,
    Active(u32),
    Spent,
}

#[derive(Clone, Debug)]
pub struct Sim {
    pub w: i32,
    pub h: i32,
    pub c: Vec<Cell>,
    /// Gate groups: 0 none, 1 shut at the start, 2 open at the start.
    pub gate: Vec<u8>,
    pub gate_phase: bool,
    /// Pipe ends: the cell each pipe leads to.
    pub pipe_to: Vec<(u8, usize, usize)>,
    pub px: i32,
    pub py: i32,
    pub alive: bool,
    pub done: bool,
    pub death: Option<Death>,
    pub facing: i32,
    pub act: Act,
    push: u8,
    pub tick: u32,
    pub got: u32,
    pub time_left: u32,
    pub exit_open: bool,
    pub rules: Rules,
    rng: u32,
    pub trans: TransState,
    pub gravity: i32,
    grav_left: u32,
    pub static_count: u32,
    /// The direction each thing moved in to reach its cell this tick (1 to
    /// 4), for drawing it on its way.
    pub moved: Vec<u8>,
    pub ev: Vec<Ev>,
}

/// The cell a chamber file's character stands for.
pub fn kind_of(ch: u8) -> Cell {
    let k = match ch {
        b'.' => K::Dirt,
        b'W' => K::Steel,
        b'#' => K::Brick,
        b'o' => K::Block,
        b'*' => K::Bit,
        b'X' => K::Exit,
        b'P' => K::Player,
        b'q' | b'Q' => K::Orphan,
        b'd' | b'D' => K::Daemon,
        b'f' => K::Fork,
        b's' => K::Static,
        b't' => K::Trans,
        b'=' => K::Gate,
        b'B' => K::Bell,
        b'1'..=b'9' => K::Pipe,
        _ => K::Empty,
    };
    let mut c = Cell::new(k);
    match ch {
        b'1'..=b'9' => c.d = ch - b'0',
        // Orphans set off to the left, daemons downwards.
        b'q' | b'f' => c.d = 3,
        b'd' => c.d = 2,
        b'Q' => {
            c.d = 3;
            c.f = SLEEP | CRON;
        }
        b'D' => {
            c.d = 2;
            c.f = SLEEP | CRON;
        }
        _ => {}
    }
    c
}

fn round(k: K) -> bool {
    matches!(k, K::Block | K::Bit | K::Brick)
}

impl Sim {
    pub fn new(ch: &Chamber, d: Difficulty) -> Sim {
        let (w, h) = (ch.w as i32, ch.h as i32);
        let c: Vec<Cell> = ch.map.iter().map(|&m| kind_of(m)).collect();
        let gate = ch
            .map
            .iter()
            .map(|&m| match m {
                b'=' => 1,
                b'_' => 2,
                _ => 0,
            })
            .collect();
        let start = ch.map.iter().position(|&m| m == b'P').unwrap_or(0) as i32;
        let mut pipe_to = Vec::new();
        for n in 1..=9u8 {
            let ends: Vec<usize> = ch
                .map
                .iter()
                .enumerate()
                .filter(|(_, &m)| m == b'0' + n)
                .map(|(i, _)| i)
                .collect();
            if ends.len() == 2 {
                pipe_to.push((n, ends[0], ends[1]));
            }
        }
        // A seed from the map, so every chamber has its own Static.
        let seed = ch.map.iter().fold(0x9e37_79b9u32, |h, &b| {
            (h ^ b as u32).wrapping_mul(0x0100_0193)
        });
        let rules = Rules::new(ch, d);
        Sim {
            w,
            h,
            static_count: c.iter().filter(|c| c.k == K::Static).count() as u32,
            c,
            gate,
            gate_phase: false,
            pipe_to,
            px: start % w,
            py: start / w,
            alive: true,
            done: false,
            death: None,
            facing: 1,
            act: Act::Idle,
            push: 0,
            tick: 0,
            got: 0,
            time_left: rules.time,
            exit_open: false,
            rules,
            rng: seed | 1,
            trans: TransState::Dormant,
            gravity: 1,
            grav_left: 0,
            moved: vec![0; (w * h) as usize],
            ev: Vec::new(),
        }
    }

    /// A hash of everything that decides what happens next.
    #[cfg(test)]
    pub fn key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.c.hash(&mut h);
        (self.px, self.py, self.got, self.tick, self.rng, self.push).hash(&mut h);
        (self.trans, self.gravity, self.gate_phase, self.alive).hash(&mut h);
        h.finish()
    }

    fn rand(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    /// The cell at (x, y); outside the chamber is bedrock.
    pub fn get(&self, x: i32, y: i32) -> Cell {
        self.idx(x, y)
            .map(|i| self.c[i])
            .unwrap_or(Cell::new(K::Steel))
    }

    pub fn kind(&self, x: i32, y: i32) -> K {
        self.get(x, y).k
    }

    fn set(&mut self, x: i32, y: i32, c: Cell) {
        if let Some(i) = self.idx(x, y) {
            self.c[i] = c;
        }
    }

    /// Move what is at (x, y) one cell in direction `d`.
    fn shift(&mut self, x: i32, y: i32, d: u8, mut c: Cell) {
        let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
        c.f |= SCAN;
        self.set(x, y, Cell::new(K::Empty));
        self.set(nx, ny, c);
        if let Some(i) = self.idx(nx, ny) {
            self.moved[i] = d + 1;
        }
    }

    pub fn seconds_left(&self) -> u32 {
        self.time_left.div_ceil(TICKS_PER_SEC)
    }

    /// One tick of the chamber.
    pub fn step(&mut self, cmd: Cmd) {
        self.ev.clear();
        self.moved.iter_mut().for_each(|m| *m = 0);
        for c in self.c.iter_mut() {
            c.f &= !SCAN;
        }
        self.bells();
        let enemy_tick = (self.rules.enemy_mask >> (self.tick % 6)) & 1 == 1;
        let mut can_grow = false;
        let mut statics = 0;
        let fast = self.tick >= self.rules.static_fast;
        let (w, h) = (self.w, self.h);
        for row in 0..h {
            let y = if self.gravity > 0 { row } else { h - 1 - row };
            for x in 0..w {
                let i = (y * w + x) as usize;
                let c = self.c[i];
                if c.f & SCAN != 0 {
                    continue;
                }
                match c.k {
                    K::Player => self.player(x, y, cmd),
                    K::Block | K::Bit => self.fall(x, y, c),
                    K::Orphan | K::Daemon | K::Fork => self.enemy(x, y, c, enemy_tick),
                    K::Static => {
                        statics += 1;
                        let room = (0..4)
                            .any(|d| matches!(self.kind(x + DX[d], y + DY[d]), K::Empty | K::Dirt));
                        can_grow |= room;
                        let chance = if fast { 18 } else { 3 };
                        if room && self.rand() % 100 < chance {
                            let d = (self.rand() % 4) as usize;
                            let (nx, ny) = (x + DX[d], y + DY[d]);
                            if matches!(self.kind(nx, ny), K::Empty | K::Dirt) {
                                let mut s = Cell::new(K::Static);
                                s.f = SCAN;
                                self.set(nx, ny, s);
                                statics += 1;
                            }
                        }
                    }
                    K::Boom => {
                        let mut b = c;
                        if b.d >= 3 {
                            let mut out = Cell::new(b.x);
                            out.f = SCAN;
                            self.c[i] = out;
                        } else {
                            b.d += 1;
                            self.c[i] = b;
                        }
                    }
                    _ => {}
                }
            }
        }
        self.static_count = statics;
        if statics > 0 {
            if statics >= self.rules.static_max {
                self.convert_static(K::Block);
                self.ev.push(Ev::StaticBlocks);
            } else if !can_grow {
                self.convert_static(K::Bit);
                self.ev.push(Ev::StaticBits);
            }
        }
        if self.rules.fork_max > 0 && self.tick % self.rules.fork_every == self.rules.fork_every - 1
        {
            self.split_forks();
        }
        if let TransState::Active(n) = self.trans {
            self.trans = if n <= 1 {
                TransState::Spent
            } else {
                TransState::Active(n - 1)
            };
        }
        if !self.exit_open && self.got >= self.rules.quota {
            self.exit_open = true;
            self.ev.push(Ev::ExitOpen);
        }
        if self.alive && !self.done {
            self.time_left = self.time_left.saturating_sub(1);
            if self.time_left > 0
                && self.time_left <= 10 * TICKS_PER_SEC
                && self.time_left % TICKS_PER_SEC == 0
            {
                self.ev.push(Ev::TimeWarn);
            }
            if self.time_left == 0 {
                self.alive = false;
                self.death = Some(Death::Time);
                self.ev.push(Ev::Died(Death::Time));
            }
        }
        self.tick += 1;
    }

    fn bells(&mut self) {
        if self.grav_left > 0 {
            self.grav_left -= 1;
            if self.grav_left == 0 {
                self.gravity = 1;
                self.ev.push(Ev::Gravity(false));
            }
        }
        let every = self.rules.bell_every;
        if every == 0 {
            return;
        }
        let phase = self.tick % every;
        if phase + 21 == every || phase + 11 == every {
            self.ev.push(Ev::BellWarn);
        }
        if phase + 1 != every {
            return;
        }
        self.ev.push(Ev::Bell);
        if self.rules.swap {
            self.gate_phase = !self.gate_phase;
            self.apply_gates();
            self.ev.push(Ev::Gates);
        }
        if self.rules.gravity {
            self.gravity = -1;
            self.grav_left = self.rules.gravity_time;
            self.ev.push(Ev::Gravity(true));
        }
        if self.rules.wake {
            for c in self.c.iter_mut() {
                if c.f & CRON != 0 {
                    c.f ^= SLEEP;
                }
            }
        }
    }

    /// Gates of group 1 are shut while the phase is false, group 2 while it
    /// is true. A gate with something in it stays open.
    fn apply_gates(&mut self) {
        for i in 0..self.c.len() {
            let g = self.gate[i];
            if g == 0 {
                continue;
            }
            let shut = (g == 1) != self.gate_phase;
            match (shut, self.c[i].k) {
                (true, K::Empty) => self.c[i] = Cell::new(K::Gate),
                (false, K::Gate) => self.c[i] = Cell::new(K::Empty),
                _ => {}
            }
        }
    }

    fn convert_static(&mut self, to: K) {
        for c in self.c.iter_mut() {
            if c.k == K::Static {
                *c = Cell::new(to);
                c.f = SCAN;
            }
        }
        self.static_count = 0;
    }

    fn split_forks(&mut self) {
        let mut n = self.c.iter().filter(|c| c.k == K::Fork).count() as u32;
        let forks: Vec<usize> = (0..self.c.len())
            .filter(|&i| self.c[i].k == K::Fork)
            .collect();
        for i in forks {
            if n >= self.rules.fork_max {
                break;
            }
            let (x, y) = (i as i32 % self.w, i as i32 / self.w);
            let d0 = self.c[i].d;
            for k in 0..4u8 {
                let d = (d0 + 2 + k) % 4;
                let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
                if self.kind(nx, ny) == K::Empty {
                    let mut f = Cell::new(K::Fork);
                    f.d = d;
                    self.set(nx, ny, f);
                    if let Some(j) = self.idx(nx, ny) {
                        self.moved[j] = d + 1;
                    }
                    self.ev.push(Ev::Split(nx, ny));
                    n += 1;
                    break;
                }
            }
        }
    }

    fn collect(&mut self, x: i32, y: i32) {
        self.got += 1;
        self.ev.push(Ev::Bit(x, y));
    }

    fn kill_player(&mut self, how: Death) {
        if self.alive && !self.done {
            self.alive = false;
            self.death = Some(how);
            self.ev.push(Ev::Died(how));
        }
    }

    /// A 3x3 explosion around (cx, cy) leaving `into`. Enemies caught in
    /// it go off too.
    pub fn explode(&mut self, cx: i32, cy: i32, into: K) {
        let mut queue = vec![(cx, cy, into)];
        while let Some((cx, cy, into)) = queue.pop() {
            self.ev.push(Ev::Boom(cx, cy, into));
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (x, y) = (cx + dx, cy + dy);
                    let Some(i) = self.idx(x, y) else {
                        continue;
                    };
                    let c = self.c[i];
                    match c.k {
                        K::Steel | K::Exit | K::Pipe | K::Bell | K::Trans => continue,
                        K::Player => self.kill_player(Death::Blast),
                        K::Orphan | K::Fork if (dx, dy) != (0, 0) => {
                            queue.push((x, y, K::Empty));
                        }
                        K::Daemon if (dx, dy) != (0, 0) => queue.push((x, y, K::Bit)),
                        _ => {}
                    }
                    let mut b = Cell::new(K::Boom);
                    // A fork leaves one bit where it was.
                    b.x = if c.k == K::Fork && (dx, dy) == (0, 0) {
                        K::Bit
                    } else {
                        into
                    };
                    b.f = SCAN;
                    self.c[i] = b;
                }
            }
        }
    }

    fn into_of(k: K) -> K {
        if k == K::Daemon {
            K::Bit
        } else {
            K::Empty
        }
    }

    fn fall(&mut self, x: i32, y: i32, c: Cell) {
        let g = self.gravity;
        let down = if g > 0 { 2 } else { 0 };
        let below = self.get(x, y + g);
        let falling = c.f & FALL != 0;
        match below.k {
            K::Empty => {
                let mut m = c;
                m.f |= FALL;
                self.shift(x, y, down, m);
            }
            K::Player | K::Orphan | K::Daemon | K::Fork if falling => {
                if below.k == K::Player {
                    self.kill_player(Death::Crushed);
                }
                self.explode(x, y + g, Self::into_of(below.k));
            }
            K::Trans if falling && self.trans != TransState::Spent => {
                if self.trans == TransState::Dormant {
                    self.trans = TransState::Active(self.rules.trans_time);
                }
                self.set(x, y, Cell::new(K::Empty));
                self.ev.push(Ev::Trans(x, y + g));
                if self.kind(x, y + 2 * g) == K::Empty {
                    let mut out = Cell::new(if c.k == K::Block { K::Bit } else { K::Block });
                    out.f = FALL | SCAN;
                    self.set(x, y + 2 * g, out);
                    if let Some(i) = self.idx(x, y + 2 * g) {
                        self.moved[i] = down + 1;
                    }
                }
            }
            K::Pipe => {
                if let Some((ox, oy)) = self.pipe_exit(x, y + g, down) {
                    if self.kind(ox, oy) == K::Empty {
                        let mut m = c;
                        m.f |= FALL | SCAN;
                        self.set(x, y, Cell::new(K::Empty));
                        self.set(ox, oy, m);
                        self.ev.push(Ev::Pipe(ox, oy));
                        return;
                    }
                }
                self.land(x, y, c);
            }
            k if round(k) && below.f & FALL == 0 => {
                for side in [3u8, 1] {
                    let sx = x + DX[side as usize];
                    if self.kind(sx, y) == K::Empty && self.kind(sx, y + g) == K::Empty {
                        let mut m = c;
                        m.f |= FALL;
                        self.shift(x, y, side, m);
                        return;
                    }
                }
                self.land(x, y, c);
            }
            _ => self.land(x, y, c),
        }
    }

    fn land(&mut self, x: i32, y: i32, c: Cell) {
        if c.f & FALL != 0 {
            let mut m = c;
            m.f &= !FALL;
            self.set(x, y, m);
            self.ev.push(Ev::Land(x, y, c.k));
        }
    }

    /// Where something entering pipe (x, y) going in direction `d` comes
    /// out: the cell past the other end.
    fn pipe_exit(&self, x: i32, y: i32, d: u8) -> Option<(i32, i32)> {
        let i = self.idx(x, y)?;
        let &(_, a, b) = self.pipe_to.iter().find(|p| p.1 == i || p.2 == i)?;
        let j = if a == i { b } else { a } as i32;
        Some((j % self.w + DX[d as usize], j / self.w + DY[d as usize]))
    }

    fn near(&self, x: i32, y: i32, k: K) -> bool {
        (0..4).any(|d| self.kind(x + DX[d], y + DY[d]) == k)
    }

    fn enemy(&mut self, x: i32, y: i32, c: Cell, tick: bool) {
        // Asleep it does nothing at all, not even notice NIRUX.
        let asleep = c.f & SLEEP != 0;
        if (!asleep && self.alive && !self.done && self.near(x, y, K::Player))
            || self.near(x, y, K::Static)
        {
            self.explode(x, y, Self::into_of(c.k));
            return;
        }
        if asleep || !tick {
            return;
        }
        let d = c.d;
        let (l, r) = ((d + 3) % 4, (d + 1) % 4);
        let (first, other) = if c.k == K::Daemon { (r, l) } else { (l, r) };
        let free =
            |s: &Sim, dir: u8| s.kind(x + DX[dir as usize], y + DY[dir as usize]) == K::Empty;
        let mut m = c;
        if free(self, first) {
            m.d = first;
            self.shift(x, y, first, m);
        } else if free(self, d) {
            self.shift(x, y, d, m);
        } else {
            m.d = other;
            self.set(x, y, m);
        }
    }

    fn player(&mut self, x: i32, y: i32, cmd: Cmd) {
        let Some(d) = cmd.dir else {
            self.act = Act::Idle;
            self.push = 0;
            return;
        };
        if d == 1 {
            self.facing = 1;
        } else if d == 3 {
            self.facing = -1;
        }
        let (tx, ty) = (x + DX[d as usize], y + DY[d as usize]);
        let t = self.get(tx, ty);
        if cmd.grab {
            self.push = 0;
            self.act = Act::Grab(d);
            match t.k {
                K::Dirt => {
                    self.set(tx, ty, Cell::new(K::Empty));
                    self.ev.push(Ev::Dig(tx, ty));
                }
                K::Bit => {
                    self.set(tx, ty, Cell::new(K::Empty));
                    self.collect(tx, ty);
                }
                _ => {}
            }
            return;
        }
        let me = self.get(x, y);
        let go = |s: &mut Sim, act: Act| {
            s.shift(x, y, d, me);
            s.px = tx;
            s.py = ty;
            s.act = act;
        };
        match t.k {
            K::Empty => {
                self.push = 0;
                go(self, Act::Walk(d));
            }
            K::Dirt => {
                self.push = 0;
                self.ev.push(Ev::Dig(tx, ty));
                go(self, Act::Dig(d));
            }
            K::Bit => {
                self.push = 0;
                self.collect(tx, ty);
                go(self, Act::Walk(d));
            }
            K::Exit if self.exit_open => {
                self.set(x, y, Cell::new(K::Empty));
                self.px = tx;
                self.py = ty;
                self.done = true;
                self.act = Act::Walk(d);
                self.ev.push(Ev::Cleared);
            }
            K::Block if (d == 1 || d == 3) && t.f & FALL == 0 => {
                let (bx, by) = (tx + DX[d as usize], ty);
                self.act = Act::Push(d);
                if self.kind(bx, by) == K::Empty {
                    self.push += 1;
                    if self.push >= 2 {
                        self.push = 0;
                        self.shift(tx, ty, d, t);
                        self.ev.push(Ev::Push(bx, by));
                        go(self, Act::Push(d));
                    }
                } else {
                    self.push = 0;
                }
            }
            K::Pipe => {
                self.push = 0;
                self.act = Act::Idle;
                if let Some((ox, oy)) = self.pipe_exit(tx, ty, d) {
                    let o = self.kind(ox, oy);
                    if matches!(o, K::Empty | K::Dirt | K::Bit) {
                        if o == K::Bit {
                            self.collect(ox, oy);
                        }
                        let mut p = me;
                        p.f |= SCAN;
                        self.set(x, y, Cell::new(K::Empty));
                        self.set(ox, oy, p);
                        self.px = ox;
                        self.py = oy;
                        self.act = Act::Pipe;
                        self.ev.push(Ev::Pipe(ox, oy));
                    }
                }
            }
            _ => {
                self.push = 0;
                self.act = Act::Idle;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chamber from rows; everything else default.
    fn sim(rows: &[&str]) -> Sim {
        sim_with(rows, |_| {})
    }

    fn sim_with(rows: &[&str], f: impl Fn(&mut Chamber)) -> Sim {
        let mut text = String::from("name: test\nquota: 99\ntime: 999\nmap:\n");
        for r in rows {
            text += r;
            text.push('\n');
        }
        let mut c = Chamber::parse(&text).unwrap();
        f(&mut c);
        Sim::new(&c, Difficulty::Hard)
    }

    fn row(s: &Sim, y: i32) -> String {
        (0..s.w)
            .map(|x| match s.kind(x, y) {
                K::Empty => ' ',
                K::Dirt => '.',
                K::Steel => 'W',
                K::Brick => '#',
                K::Block => 'o',
                K::Bit => '*',
                K::Exit => 'X',
                K::Player => 'P',
                K::Orphan => 'q',
                K::Daemon => 'd',
                K::Fork => 'f',
                K::Static => 's',
                K::Trans => 't',
                K::Gate => '=',
                K::Pipe => '1',
                K::Bell => 'B',
                K::Boom => '%',
            })
            .collect()
    }

    fn run(s: &mut Sim, n: usize) {
        for _ in 0..n {
            s.step(Cmd::NONE);
        }
    }

    #[test]
    fn blocks_fall_one_cell_a_tick_and_land() {
        let mut s = sim(&["WWWWW", "W o W", "W   W", "W   W", "WWWWW"]);
        s.step(Cmd::NONE);
        assert_eq!(row(&s, 2), "W o W");
        assert!(s.get(2, 2).f & FALL != 0);
        s.step(Cmd::NONE);
        assert_eq!(row(&s, 3), "W o W");
        s.step(Cmd::NONE);
        assert!(s.get(2, 3).f & FALL == 0, "landed");
        assert!(s.ev.contains(&Ev::Land(2, 3, K::Block)));
    }

    #[test]
    fn things_roll_off_round_things_but_not_off_bedrock_or_dirt() {
        // A block on a block rolls to the left first.
        let mut s = sim(&["WWWWW", "W o W", "W o W", "WWWWW"]);
        s.step(Cmd::NONE);
        assert_eq!(row(&s, 1), "Wo  W");
        s.step(Cmd::NONE);
        assert_eq!(row(&s, 2), "Woo W");
        // Blocked on the left, it rolls right.
        let mut s = sim(&["WWWWW", "W o W", "W.o W", "WWWWW"]);
        s.step(Cmd::NONE);
        assert_eq!(row(&s, 1), "W  oW");
        // A bit rolls off a memory wall too.
        let mut s = sim(&["WWWWW", "W * W", "W # W", "W   W", "WWWWW"]);
        run(&mut s, 2);
        assert_eq!(row(&s, 2), "W*# W");
        // On dirt or bedrock nothing rolls.
        let mut s = sim(&["WWWWW", "W o W", "W . W", "WWWWW"]);
        run(&mut s, 3);
        assert_eq!(row(&s, 1), "W o W");
        let mut s = sim(&["WWWWWW", "W  o W", "W WWWW", "W    W", "WWWWWW"]);
        run(&mut s, 3);
        assert_eq!(row(&s, 1), "W  o W");
    }

    #[test]
    fn a_falling_block_crushes_nirux_but_a_resting_one_does_not() {
        let mut s = sim(&["WWWWW", "W o W", "W   W", "W P W", "WWWWW"]);
        run(&mut s, 2);
        assert!(!s.alive);
        assert_eq!(s.death, Some(Death::Crushed));
        // Walking under a resting block is safe.
        let mut s = sim(&["WWWWW", "W o W", "WP. W", "WWWWW"]);
        s.step(Cmd::go(1));
        assert_eq!((s.px, s.py), (2, 2));
        run(&mut s, 4);
        assert!(s.alive);
        assert_eq!(row(&s, 1), "W o W");
    }

    #[test]
    fn crushing_an_orphan_blows_it_up_and_a_daemon_into_nine_bits() {
        let mut s = sim(&[
            "WWWWWWW", "W  o  W", "W     W", "W  q  W", "W.....W", "W.....W", "WWWWWWW",
        ]);
        // Keep the orphan in place: walls of dirt around it.
        s.set(2, 3, Cell::new(K::Dirt));
        s.set(4, 3, Cell::new(K::Dirt));
        run(&mut s, 2);
        assert!(s.ev.iter().any(|e| matches!(e, Ev::Boom(3, 3, K::Empty))));
        run(&mut s, 4);
        assert_eq!(row(&s, 3), "W     W");
        assert_eq!(row(&s, 4), "W.   .W");
        let mut s = sim(&[
            "WWWWWWW", "W  o  W", "W     W", "W.WdW.W", "W.....W", "W.....W", "WWWWWWW",
        ]);
        run(&mut s, 6);
        let bits = s.c.iter().filter(|c| c.k == K::Bit).count();
        assert_eq!(bits, 7, "nine bits, minus the two that met bedrock");
    }

    #[test]
    fn enemies_follow_walls_and_explode_next_to_nirux() {
        // An orphan keeps to its left: in a corridor it goes round.
        let mut s = sim(&["WWWWWW", "W    W", "W WW W", "W   qW", "WWWWWW"]);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..40 {
            s.step(Cmd::NONE);
            for (i, c) in s.c.iter().enumerate() {
                if c.k == K::Orphan {
                    seen.insert(i);
                }
            }
        }
        assert_eq!(seen.len(), 10, "it walked the whole ring");
        let mut s = sim(&["WWWWWW", "WP qWW", "WWWWWW"]);
        s.step(Cmd::NONE);
        s.step(Cmd::NONE);
        assert!(!s.alive);
        assert_eq!(s.death, Some(Death::Blast));
    }

    #[test]
    fn explosions_break_walls_but_not_bedrock_and_chain() {
        let mut s = sim(&[
            "WWWWWWWW", "W##o###W", "W## ###W", "W##qq##W", "W######W", "WWWWWWWW",
        ]);
        run(&mut s, 3);
        // Both orphans went off: the second was caught in the first.
        assert_eq!(s.c.iter().filter(|c| c.k == K::Orphan).count(), 0);
        run(&mut s, 5);
        assert_eq!(row(&s, 0), "WWWWWWWW");
        assert_eq!(s.kind(5, 3), K::Empty, "the second blast broke this wall");
        assert_eq!(s.kind(6, 3), K::Brick, "but not this one");
    }

    #[test]
    fn nirux_digs_collects_pushes_and_grabs() {
        let mut s = sim(&["WWWWWWW", "WP.*o W", "WWWWWWW"]);
        s.step(Cmd::go(1));
        assert!(s.ev.contains(&Ev::Dig(2, 1)));
        s.step(Cmd::go(1));
        assert_eq!(s.got, 1);
        s.step(Cmd::go(1));
        assert_eq!((s.px, s.py), (3, 1), "the first tick strains");
        s.step(Cmd::go(1));
        assert_eq!(row(&s, 1), "W   PoW");
        // Grab: take a bit without moving.
        let mut s = sim(&["WWWWW", "WP* W", "WWWWW"]);
        s.step(Cmd::grab(1));
        assert_eq!((s.got, s.px), (1, 1));
        assert_eq!(row(&s, 1), "WP  W");
    }

    #[test]
    fn the_exit_opens_at_the_quota_and_ends_the_chamber() {
        let mut s = sim_with(&["WWWWWW", "WP*X W", "WWWWWW"], |c| c.quota = [1, 1, 1]);
        s.step(Cmd::go(1));
        assert!(s.exit_open);
        assert!(s.ev.contains(&Ev::ExitOpen));
        s.step(Cmd::go(1));
        assert!(s.done);
        // Closed, it is a wall.
        let mut s = sim(&["WWWWW", "WPX W", "WWWWW"]);
        s.step(Cmd::go(1));
        assert!(!s.done && s.px == 1);
    }

    #[test]
    fn time_runs_out() {
        let mut s = sim_with(&["WWWW", "WP W", "WWWW"], |c| c.time = [10, 10, 10]);
        run(&mut s, 99);
        assert!(s.alive);
        s.step(Cmd::NONE);
        assert_eq!(s.death, Some(Death::Time));
    }

    #[test]
    fn the_static_grows_enclosed_it_turns_to_bits_too_big_to_blocks() {
        let mut s = sim(&["WWWWWWW", "W s...W", "WWWWWWW"]);
        let mut grew = false;
        for _ in 0..400 {
            s.step(Cmd::NONE);
            grew |= s.static_count > 1;
            if s.ev.contains(&Ev::StaticBits) {
                break;
            }
        }
        assert!(grew);
        assert_eq!(row(&s, 1), "W*****W");
        let mut s = sim_with(
            &["WWWWWWWWWW", "Ws.......W", "W........W", "WWWWWWWWWW"],
            |c| c.static_max = 6,
        );
        for _ in 0..800 {
            s.step(Cmd::NONE);
            if s.ev.contains(&Ev::StaticBlocks) {
                break;
            }
        }
        assert!(s.c.iter().filter(|c| c.k == K::Block).count() >= 6);
        assert_eq!(s.static_count, 0);
        // Enemies touching the Static go off.
        let mut s = sim(&["WWWWWW", "Wsq  W", "WWWWWW"]);
        s.step(Cmd::NONE);
        assert!(s.ev.iter().any(|e| matches!(e, Ev::Boom(2, 1, _))));
    }

    #[test]
    fn the_transcoder_turns_blocks_to_bits_for_a_while() {
        let mut s = sim_with(
            &[
                "WWWWW", "W o W", "W   W", "WWtWW", "W   W", "W   W", "WWWWW",
            ],
            |c| c.transcode = 1,
        );
        // The block falls onto the wall at speed and passes through.
        run(&mut s, 2);
        assert!(matches!(s.trans, TransState::Active(_)));
        run(&mut s, 2);
        assert_eq!(s.kind(2, 5), K::Bit);
        run(&mut s, 12);
        assert_eq!(s.trans, TransState::Spent);
        // Spent, it holds what lands on it.
        s.set(2, 1, Cell::new(K::Block));
        run(&mut s, 3);
        assert_eq!(s.kind(2, 2), K::Block);
    }

    #[test]
    fn pipes_carry_nirux_and_blocks() {
        let mut s = sim(&["WWWWWWWWW", "WP1W  1 W", "WWWWWWWWW"]);
        s.step(Cmd::go(1));
        assert_eq!((s.px, s.py), (7, 1));
        assert!(s.ev.contains(&Ev::Pipe(7, 1)));
        let mut s = sim(&[
            "WWWWWWW", "W o   W", "W W W W", "W 1W1 W", "W W   W", "WWWWWWW",
        ]);
        s.set(2, 1, Cell::new(K::Empty));
        s.set(2, 3, Cell::new(K::Pipe));
        s.c[3 * 7 + 2].d = 1;
        s.pipe_to = vec![(1, 3 * 7 + 2, 3 * 7 + 4)];
        s.set(2, 2, Cell::new(K::Block));
        run(&mut s, 2);
        assert_eq!(s.kind(4, 4), K::Block, "it came out under the other end");
    }

    #[test]
    fn the_bells_swap_gates_reverse_gravity_and_wake_the_cron_bound() {
        let mut s = sim_with(&["WWWWWW", "WP= _W", "WWWWWW"], |c| {
            c.bells = vec!["swap".into()];
            c.bell_every = 3;
        });
        assert_eq!(s.kind(2, 1), K::Gate);
        let mut warned = 0;
        for _ in 0..30 {
            s.step(Cmd::NONE);
            warned += s.ev.iter().filter(|e| **e == Ev::BellWarn).count();
            if s.ev.contains(&Ev::Bell) {
                break;
            }
        }
        assert_eq!(warned, 2, "two warnings first");
        assert_eq!(s.kind(2, 1), K::Empty);
        assert_eq!(s.kind(4, 1), K::Gate);
        let mut s = sim_with(&["WWWW", "W  W", "W  W", "Wo W", "WWWW"], |c| {
            c.bells = vec!["gravity".into()];
            c.bell_every = 3;
            c.gravity_time = 1;
        });
        run(&mut s, 30);
        assert_eq!(s.gravity, -1);
        run(&mut s, 3);
        assert_eq!(s.kind(1, 1), K::Block, "it fell up");
        run(&mut s, 9);
        assert_eq!(s.gravity, 1);
        run(&mut s, 3);
        assert_eq!(s.kind(1, 3), K::Block, "and down again");
        let mut s = sim_with(&["WWWWWW", "W   QW", "WWWWWW"], |c| {
            c.bells = vec!["wake".into()];
            c.bell_every = 3;
        });
        run(&mut s, 20);
        assert_eq!(s.kind(4, 1), K::Orphan, "asleep until the bell");
        run(&mut s, 12);
        assert_ne!(s.kind(4, 1), K::Orphan, "awake after it");
    }

    #[test]
    fn forks_split_and_leave_a_bit_when_crushed() {
        let mut s = sim_with(&["WWWWWWW", "W    fW", "WWWWWWW"], |c| {
            c.fork_every = 1;
            c.fork_max = 3;
        });
        run(&mut s, 40);
        assert_eq!(s.c.iter().filter(|c| c.k == K::Fork).count(), 3);
        let mut s = sim(&["WWWWW", "W o W", "W   W", "W#f#W", "W###W", "WWWWW"]);
        run(&mut s, 8);
        assert_eq!(s.c.iter().filter(|c| c.k == K::Bit).count(), 1);
    }

    #[test]
    fn the_same_commands_give_the_same_game() {
        let c = super::super::chamber::builtin(9);
        let mut a = Sim::new(&c, Difficulty::Normal);
        let mut b = Sim::new(&c, Difficulty::Normal);
        let cmds = decode("R5D3L2.20U4r3");
        for &m in cmds.iter().cycle().take(600) {
            a.step(m);
            b.step(m);
        }
        assert_eq!(a.key(), b.key());
        assert_eq!(encode(&decode("R4D2.10lU")), "R4D2.10lU");
    }
}
