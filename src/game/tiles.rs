//! The tiles of Deep Storage, drawn by code at 16x16 in the C64 colours,
//! with double wide pixels where the C64's multicolour mode would have had
//! them: dirt, bedrock, memory walls, dead blocks, bits, the exit with
//! ECHO's shard, the enemies, the Static, the transcoder, gates, pipes,
//! bells and explosions.
use super::common::hash;
use super::sim::{Cell, TransState, K, SLEEP};
use crate::fb::Fb;
use crate::palette::*;

pub const T: i32 = 16;

/// The colours of a chamber's dirt and walls.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub dirt: [u8; 3],
    pub wall: [u8; 3],
}

pub fn look(name: &str) -> Look {
    match name {
        "moss" => Look {
            dirt: [BROWN, GREEN, LGREEN],
            wall: [DGREY, GREY, LGREY],
        },
        "slate" => Look {
            dirt: [BLUE, LBLUE, CYAN],
            wall: [PURPLE, LRED, WHITE],
        },
        "ember" => Look {
            dirt: [BROWN, RED, ORANGE],
            wall: [ORANGE, YELLOW, WHITE],
        },
        "ash" => Look {
            dirt: [DGREY, GREY, LGREY],
            wall: [BLUE, LBLUE, CYAN],
        },
        "void" => Look {
            dirt: [BLUE, PURPLE, LRED],
            wall: [DGREY, GREY, LBLUE],
        },
        _ => Look {
            dirt: [BROWN, ORANGE, YELLOW],
            wall: [RED, LRED, ORANGE],
        },
    }
}

/// The colour of each pipe pair.
pub fn pipe_color(n: u8) -> u8 {
    [
        CYAN, YELLOW, LGREEN, LRED, LBLUE, ORANGE, PURPLE, WHITE, GREY,
    ][(n as usize + 8) % 9]
}

/// A double wide pixel.
fn dp(fb: &mut Fb, x: i32, y: i32, c: u8) {
    fb.set(x, y, c);
    fb.set(x + 1, y, c);
}

pub fn dirt(fb: &mut Fb, x: i32, y: i32, cx: i32, cy: i32, l: &Look) {
    // Dark ground with specks in a loose grid, the way the old digging
    // games drew it: calm enough that what lies in it stands out.
    fb.rect(x, y, T, T, l.dirt[0]);
    for by in 0..4 {
        for bx in 0..4 {
            let h = hash(cx * 4 + bx, cy * 4 + by);
            let px = x + bx * 4 + (h % 2) as i32 * 2;
            let py = y + by * 4 + ((h >> 3) % 4) as i32;
            dp(fb, px, py, l.dirt[1]);
            if h % 7 == 0 {
                dp(fb, px, py - 1, l.dirt[2]);
            } else if h % 5 == 0 {
                dp(
                    fb,
                    x + bx * 4 + 2 - (h % 2) as i32 * 2,
                    y + by * 4 + ((h >> 6) % 4) as i32,
                    BLACK,
                );
            }
        }
    }
}

pub fn steel(fb: &mut Fb, x: i32, y: i32) {
    fb.rect(x, y, T, T, GREY);
    fb.hline(x, x + T - 1, y, LGREY);
    fb.rect(x, y, 1, T, LGREY);
    fb.hline(x, x + T - 1, y + T - 1, DGREY);
    fb.rect(x + T - 1, y, 1, T, DGREY);
    fb.hline(x + 2, x + T - 3, y + 7, DGREY);
    fb.hline(x + 2, x + T - 3, y + 8, LGREY);
    for (rx, ry) in [(3, 3), (12, 3), (3, 12), (12, 12)] {
        fb.set(x + rx, y + ry, WHITE);
        fb.set(x + rx + 1, y + ry + 1, DGREY);
    }
}

pub fn brick(fb: &mut Fb, x: i32, y: i32, cx: i32, cy: i32, l: &Look) {
    fb.rect(x, y, T, T, l.wall[0]);
    for row in 0..4 {
        let yy = y + row * 4;
        fb.hline(x, x + T - 1, yy + 3, BLACK);
        let off = if row % 2 == 0 { 0 } else { 4 };
        for b in 0..3 {
            let bx = x + off + b * 8 - 4;
            fb.rect(bx.max(x), yy, 1, 3, BLACK);
            let (x0, x1) = ((bx + 1).max(x), (bx + 7).min(x + T - 1));
            if x0 <= x1 {
                fb.hline(x0, x1, yy, l.wall[1]);
            }
            // A contact on every memory chip, lit now and then.
            let h = hash(cx * 4 + b, cy * 4 + row);
            if h % 3 == 0 && bx + 4 >= x && bx + 4 < x + T {
                fb.set(bx + 4, yy + 1, l.wall[2]);
            }
        }
    }
}

pub fn block(fb: &mut Fb, x: i32, y: i32, cx: i32, cy: i32) {
    // A rounded cube of dead memory, cracked.
    fb.rect(x + 2, y + 1, 12, 14, BLACK);
    fb.rect(x + 1, y + 2, 14, 12, BLACK);
    fb.rect(x + 2, y + 2, 12, 12, GREY);
    fb.rect(x + 3, y + 2, 10, 1, LGREY);
    fb.rect(x + 2, y + 3, 1, 9, LGREY);
    fb.set(x + 3, y + 3, WHITE);
    fb.set(x + 4, y + 3, WHITE);
    fb.hline(x + 3, x + 13, y + 13, DGREY);
    fb.rect(x + 13, y + 4, 1, 9, DGREY);
    for py in 4..12 {
        for px in (4..12).step_by(2) {
            if (px + py) % 4 == 0 {
                fb.set(x + px, y + py, DGREY);
            }
        }
    }
    let h = hash(cx, cy);
    let (a, b) = (4 + (h % 5) as i32, 4 + ((h >> 4) % 5) as i32);
    fb.line(x + a, y + 3, x + a + 2, y + 7, BLACK);
    fb.line(x + a + 2, y + 7, x + b + 1, y + 11, BLACK);
    fb.set(x + 11, y + 11, if h % 2 == 0 { BROWN } else { RED });
}

pub fn bit(fb: &mut Fb, x: i32, y: i32, cx: i32, cy: i32, t: u32) {
    // A small green crystal with the Core diamond's light.
    let (mx, my) = (x + 8, y + 8);
    for dy in -6i32..=6 {
        let half = 6 - dy.abs();
        for dx in -half..=half {
            let edge = dx.abs() == half || dy.abs() == 6;
            let c = if edge {
                BLACK
            } else if dy < 0 && dx < 0 && dx.abs() + 1 == half {
                WHITE
            } else if dy < 0 || dx < 0 {
                LGREEN
            } else {
                GREEN
            };
            fb.set(mx + dx, my + dy, c);
        }
    }
    fb.set(mx - 1, my - 2, LGREEN);
    fb.set(mx, my, WHITE);
    // A glint that wanders from crystal to crystal.
    let ph = (t / 4 + hash(cx, cy) % 64) % 64;
    if ph < 5 {
        let r = [1, 2, 3, 2, 1][ph as usize];
        fb.hline(mx - r - 1, mx + r - 1, my - 3, WHITE);
        fb.rect(mx - 1, my - 3 - r, 1, r * 2 + 1, WHITE);
    }
}

pub fn exit(fb: &mut Fb, x: i32, y: i32, open: bool, t: u32) {
    fb.rect(x, y, T, T, DGREY);
    fb.frame(x, y, T, T, GREY);
    fb.hline(x, x + T - 1, y, LGREY);
    fb.rect(x + 3, y + 2, 10, 12, BLACK);
    // ECHO's shard: a tall splinter of the Core's light.
    let pulse = (t / 5) % 6;
    let (a, b, c) = if open {
        if pulse < 3 {
            (WHITE, LGREEN, GREEN)
        } else {
            (LGREEN, GREEN, WHITE)
        }
    } else {
        (DGREY, GREY, DGREY)
    };
    for dy in 0..10 {
        let w = [1, 1, 2, 2, 3, 3, 2, 2, 1, 1][dy as usize];
        for dx in -w..=w {
            let col = if dx < 0 {
                a
            } else if dx == 0 {
                b
            } else {
                c
            };
            fb.set(x + 8 + dx - 1, y + 3 + dy, col);
        }
    }
    if open {
        for k in 0..4u32 {
            let ang = (t as f32 * 0.05) + k as f32 * std::f32::consts::FRAC_PI_2;
            let (dx, dy) = ((ang.cos() * 7.0) as i32, (ang.sin() * 7.0) as i32);
            fb.set(x + 7 + dx, y + 8 + dy, WHITE);
        }
    }
}

pub fn orphan(fb: &mut Fb, x: i32, y: i32, t: u32, asleep: bool) {
    // A wandering process: a hot core with its threads whirling round it.
    let (mx, my) = (x + 8, y + 8);
    let (a, b, c) = if asleep {
        (DGREY, GREY, BROWN)
    } else {
        (RED, ORANGE, YELLOW)
    };
    fb.disc(mx, my, 5, BLACK);
    fb.disc(mx, my, 4, a);
    fb.disc(mx, my, 3, b);
    fb.disc(mx - 1, my - 1, 1, c);
    if !asleep && t % 10 < 5 {
        fb.set(mx - 1, my - 1, WHITE);
    }
    let spin = if asleep { 0.6 } else { t as f32 * 0.22 };
    for k in 0..3 {
        let ang = spin + k as f32 * std::f32::consts::TAU / 3.0;
        let (dx, dy) = (
            (ang.cos() * 6.5).round() as i32,
            (ang.sin() * 6.5).round() as i32,
        );
        let col = if asleep {
            GREY
        } else {
            [YELLOW, WHITE, LRED][k]
        };
        fb.rect(mx + dx - 1, my + dy - 1, 2, 2, col);
    }
}

pub fn daemon(fb: &mut Fb, x: i32, y: i32, t: u32, asleep: bool) {
    // Winged, with burning eyes; the wings fold when it sleeps.
    let flap = if asleep { 0 } else { ((t / 4) % 4) as i32 };
    let lift = [0, -2, -3, -1][flap as usize];
    let wing = if asleep { DGREY } else { LBLUE };
    for s in [-1, 1] {
        let tip_x = x + 8 + s * 7;
        let tip_y = y + 4 + lift;
        fb.poly(
            &[
                ((x + 8) as f32, (y + 7) as f32),
                (tip_x as f32, tip_y as f32),
                ((x + 8 + s * 5) as f32, (y + 11) as f32),
            ],
            wing,
        );
        fb.line(x + 8, y + 7, tip_x, tip_y, if asleep { GREY } else { CYAN });
    }
    fb.disc(x + 8, y + 9, 4, BLACK);
    fb.disc(x + 8, y + 9, 3, PURPLE);
    fb.hline(x + 6, x + 10, y + 6, PURPLE);
    fb.set(x + 6, y + 5, PURPLE);
    fb.set(x + 10, y + 5, PURPLE);
    let eye = if asleep {
        DGREY
    } else if t % 30 < 26 {
        LRED
    } else {
        WHITE
    };
    fb.set(x + 7, y + 8, eye);
    fb.set(x + 9, y + 8, eye);
    fb.hline(x + 7, x + 9, y + 11, BLACK);
}

pub fn fork(fb: &mut Fb, x: i32, y: i32, t: u32) {
    // Two cells pulling apart and closing again.
    let w = (((t as f32) * 0.12).sin() * 1.5).round() as i32;
    for (dx, c, hi) in [(-3 - w, CYAN, WHITE), (3 + w, LBLUE, CYAN)] {
        fb.disc(x + 8 + dx, y + 8, 5, BLACK);
        fb.disc(x + 8 + dx, y + 8, 4, c);
        fb.set(x + 7 + dx, y + 6, hi);
        fb.set(x + 6 + dx, y + 7, hi);
        fb.set(x + 8 + dx, y + 9, BLUE);
    }
    fb.hline(x + 6 - w, x + 10 + w, y + 8, WHITE);
    fb.set(x + 8, y + 8, if t % 10 < 5 { YELLOW } else { WHITE });
}

pub fn static_noise(fb: &mut Fb, x: i32, y: i32, cx: i32, cy: i32, t: u32) {
    // Snow with blood in it, never still.
    let k = t / 3;
    for py in 0..T {
        for px in (0..T).step_by(2) {
            let h = hash(cx * 16 + px + k as i32 * 7, cy * 16 + py - k as i32 * 13);
            let c = match h % 16 {
                0..=2 => LRED,
                3..=4 => RED,
                5..=6 => WHITE,
                7 => LGREY,
                8 => PURPLE,
                _ => BLACK,
            };
            dp(fb, x + px, y + py, c);
        }
    }
    // A bright tear across it now and then.
    if (hash(cx, cy) + k) % 23 == 0 {
        fb.hline(x, x + T - 1, y + (k % 16) as i32, WHITE);
    }
}

pub fn transcoder(fb: &mut Fb, x: i32, y: i32, cx: i32, state: TransState, t: u32) {
    fb.rect(x, y, T, T, BLACK);
    let active = matches!(state, TransState::Active(_));
    for py in 0..T {
        let c = match state {
            TransState::Active(_) => {
                RAMP_BLUE[((py + (t / 2) as i32 + cx * 3).rem_euclid(14) / 2) as usize]
            }
            TransState::Dormant => {
                if py % 4 == 1 {
                    BLUE
                } else {
                    DGREY
                }
            }
            TransState::Spent => {
                if py % 4 == 1 {
                    DGREY
                } else {
                    BLACK
                }
            }
        };
        fb.hline(x + 1, x + T - 2, y + py, c);
    }
    // The glyph: an arrow down through a gap.
    let g = if active { WHITE } else { GREY };
    fb.rect(x + 7, y + 3, 2, 7, g);
    fb.hline(x + 4, x + 11, y + 10, g);
    fb.hline(x + 5, x + 10, y + 11, g);
    fb.hline(x + 6, x + 9, y + 12, g);
    fb.rect(x, y, 1, T, GREY);
    fb.rect(x + T - 1, y, 1, T, DGREY);
}

pub fn gate(fb: &mut Fb, x: i32, y: i32) {
    fb.rect(x, y, T, T, BLACK);
    fb.hline(x, x + T - 1, y + 1, BROWN);
    fb.hline(x, x + T - 1, y + 14, BROWN);
    for b in 0..4 {
        let bx = x + 2 + b * 4;
        fb.rect(bx, y, 2, T, YELLOW);
        fb.rect(bx + 1, y, 1, T, ORANGE);
        fb.set(bx, y, WHITE);
    }
}

/// An open gate: only its rails on the floor.
pub fn gate_open(fb: &mut Fb, x: i32, y: i32) {
    fb.hline(x, x + T - 1, y + 1, BROWN);
    fb.hline(x, x + T - 1, y + 14, BROWN);
    for b in 0..4 {
        fb.set(x + 2 + b * 4, y, DGREY);
        fb.set(x + 2 + b * 4, y + 15, DGREY);
    }
}

pub fn pipe(fb: &mut Fb, x: i32, y: i32, n: u8, t: u32) {
    steel(fb, x, y);
    let c = pipe_color(n);
    fb.disc(x + 8, y + 8, 6, BLACK);
    fb.circle(x + 8, y + 8, 6, c);
    fb.circle(x + 8, y + 8, 5, DGREY);
    let a = t as f32 * 0.15;
    for k in 0..3 {
        let aa = a + k as f32 * 2.1;
        fb.set(
            x + 8 + (aa.cos() * 3.0) as i32,
            y + 8 + (aa.sin() * 3.0) as i32,
            if k == 0 { WHITE } else { c },
        );
    }
}

pub fn bell(fb: &mut Fb, x: i32, y: i32, ring: u32, t: u32) {
    steel(fb, x, y);
    fb.rect(x + 2, y + 2, 12, 12, BLACK);
    let swing = if ring > 0 {
        ((t as f32 * 0.6).sin() * 2.0).round() as i32
    } else {
        0
    };
    let c = if ring > 0 && t % 6 < 3 { WHITE } else { YELLOW };
    let bx = x + 8 + swing;
    fb.hline(bx - 1, bx + 1, y + 3, c);
    fb.hline(bx - 2, bx + 2, y + 4, c);
    fb.rect(bx - 3, y + 5, 7, 4, c);
    fb.hline(bx - 4, bx + 4, y + 9, c);
    fb.hline(bx - 5, bx + 5, y + 10, ORANGE);
    fb.set(bx, y + 12, ORANGE);
    fb.set(bx - 2, y + 5, WHITE);
}

pub fn boom(fb: &mut Fb, x: i32, y: i32, stage: u8, into: K, t: u32) {
    let (mx, my) = (x + 8, y + 8);
    let bits = into == K::Bit;
    let ramp: [u8; 4] = if bits {
        [WHITE, LGREEN, GREEN, DGREY]
    } else {
        [WHITE, YELLOW, ORANGE, RED]
    };
    let s = stage.min(3) as usize;
    let r = [5, 8, 8, 6][s];
    for dy in -r..=r {
        for dx in -r..=r {
            let d = dx * dx + dy * dy;
            if d > r * r {
                continue;
            }
            let h = hash(mx + dx + t as i32, my + dy);
            let k =
                ((d as f32).sqrt() as usize * 3 / r.max(1) as usize + s + (h % 2) as usize).min(3);
            if s >= 2 && h % 3 == 0 {
                continue;
            }
            fb.set(mx + dx, my + dy, ramp[k]);
        }
    }
}

/// Everything but the hero, the empty floor and dirt (drawn by the
/// caller, which knows the neighbours).
pub fn thing(fb: &mut Fb, c: Cell, x: i32, y: i32, cx: i32, cy: i32, ctx: &Ctx) {
    match c.k {
        K::Steel => steel(fb, x, y),
        K::Brick => brick(fb, x, y, cx, cy, ctx.look),
        K::Block => block(fb, x, y, cx, cy),
        K::Bit => bit(fb, x, y, cx, cy, ctx.t),
        K::Exit => exit(fb, x, y, ctx.exit_open, ctx.t),
        K::Orphan => orphan(fb, x, y, ctx.t + (cx * 5) as u32, c.f & SLEEP != 0),
        K::Daemon => daemon(fb, x, y, ctx.t + (cy * 3) as u32, c.f & SLEEP != 0),
        K::Fork => fork(fb, x, y, ctx.t + (cx * 7) as u32),
        K::Static => static_noise(fb, x, y, cx, cy, ctx.t),
        K::Trans => transcoder(fb, x, y, cx, ctx.trans, ctx.t),
        K::Gate => gate(fb, x, y),
        K::Pipe => pipe(fb, x, y, c.d, ctx.t),
        K::Bell => bell(fb, x, y, ctx.ring, ctx.t),
        K::Boom => boom(fb, x, y, c.d, c.x, ctx.t),
        K::Dirt => dirt(fb, x, y, cx, cy, ctx.look),
        K::Empty | K::Player => {}
    }
}

pub struct Ctx<'a> {
    pub look: &'a Look,
    pub t: u32,
    pub exit_open: bool,
    pub trans: TransState,
    /// Frames the bells have left to swing.
    pub ring: u32,
}
