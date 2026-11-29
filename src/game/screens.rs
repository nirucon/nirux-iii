//! Drawing the screens around the chambers: the title with its raster
//! bars, logo and sine scroller, the menus, the prologue, ECHO's briefings,
//! pause, chamber clear, game over, the high scores and name entry, the
//! chamber lists and the ending.
use super::chamber::{self, Chamber};
use super::common::{hash, Stars};
use super::{Game, Run, Scr, LEVELS};
use crate::fb::{text_w, Fb, H, W};
use crate::palette::*;
use std::sync::OnceLock;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const SCROLL: &str = "NIRUX III ...  CHAMBERS OF DOOM ...  ECHO WAS TORN INTO SHARDS THAT FELL \
    INTO DEEP STORAGE, AND THE STATIC SEEPS IN WHERE SHE WAS ...  ARROWS OR WASD DIG, \
    HOLD CTRL, X OR SPACE WITH A DIRECTION TO TAKE WITHOUT MOVING ...  COLLECT THE BITS, \
    THEN TAKE THE SHARD AT THE EXIT ...  NEVER STAND UNDER A FALLING BLOCK ...  \
    ESC PAUSES, F11 FULLSCREEN, M MUTES, GAMEPADS WORK TOO ...  BUILD YOUR OWN CHAMBERS \
    IN THE EDITOR ...  AN ORIGINAL GAME FOR THE NIRUX DESKTOP ...  DIG, NIRUX ...          ";

/// The prologue, page by page. Lines fit the screen (38 characters).
const STORY: [&[&str]; 4] = [
    &[
        "NULL IS GONE. THE UNDERCROFT IS",
        "QUIET, AND THE GUARDIAN RESTS.",
        "",
        "THEN ECHO FALLS SILENT.",
    ],
    &[
        "WHEN NULL VANISHED, IT TORE ECHO",
        "INTO SHARDS. THEY FELL INTO",
        "DEEP STORAGE, THE CORE'S FORGOTTEN",
        "MEMORY BANKS UNDER THE UNDERCROFT.",
    ],
    &[
        "ITS DEPTHS ARE THE CHAMBERS OF DOOM.",
        "",
        "AND INTO THE VOID ECHO LEFT",
        "SEEPS THE STATIC: THE NOISE",
        "OUTSIDE EVERYTHING.",
    ],
    &[
        "",
        "",
        "",
        "",
        "DIG, NIRUX.",
        "BRING HER HOME, SHARD BY SHARD.",
    ],
];

pub const STORY_PAGES: usize = STORY.len();

/// How many characters a page types out.
pub fn story_page_len(p: usize) -> usize {
    STORY
        .get(p)
        .map(|l| l.iter().map(|s| s.len() + 4).sum())
        .unwrap_or(0)
}

fn stars() -> &'static std::sync::Mutex<Stars> {
    static S: OnceLock<std::sync::Mutex<Stars>> = OnceLock::new();
    S.get_or_init(|| std::sync::Mutex::new(Stars::new(90, 99)))
}

/// Falling shards of ECHO: green splinters drifting down the screen.
fn falling_shards(fb: &mut Fb, t: u32, n: i32, y0: i32, y1: i32) {
    for i in 0..n {
        let h = hash(i, 31);
        let x = (h % W as u32) as i32;
        let speed = 1 + (h >> 9) as i32 % 3;
        let span = y1 - y0 + 20;
        let y = y0 + ((h >> 4) as i32 % span + t as i32 * speed / 2).rem_euclid(span) - 10;
        let c = [LGREEN, GREEN, WHITE][(h >> 12) as usize % 3];
        fb.set(x, y, c);
        fb.set(x, y + 1, c);
        fb.set(x + 1, y + 1, GREEN);
        fb.set(x, y + 2, GREEN);
        if (i as u32 + t / 6) % 9 == 0 {
            fb.set(x - 1, y, WHITE);
        }
    }
}

/// Rows of red noise tearing across the picture: the Static.
fn static_rows(fb: &mut Fb, t: u32, n: u32, y0: i32, h: i32) {
    let mut r = t.wrapping_mul(2_654_435_761) | 1;
    for _ in 0..n {
        r = r.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let y = y0 + (r >> 8) as i32 % h.max(1);
        let len = (r >> 20) as i32 % 120 + 20;
        let x = (r >> 4) as i32 % W;
        for k in 0..len {
            let c = if (k + y) % 3 == 0 { LRED } else { RED };
            if (r >> (k % 16)) & 1 == 1 {
                fb.set(x + k - 60, y, c);
            }
        }
    }
}

/// A line of ECHO's speech: '#' is noise, a flickering block where the
/// signal is lost.
fn noisy_text(fb: &mut Fb, x: i32, y: i32, s: &str, c: u8, t: u32) {
    for (i, ch) in s.chars().enumerate() {
        let cx = x + i as i32 * 8;
        if ch == '#' {
            let h = hash(i as i32 + y, (t / 3) as i32);
            for py in 0..7 {
                for px in 0..8 {
                    if (h >> ((px + py * 3) % 24)) & 1 == 1 {
                        fb.set(cx + px, y + py, if h & 0x40 != 0 { GREY } else { DGREY });
                    }
                }
            }
        } else {
            fb.char(cx, y, ch, c);
        }
    }
}

pub fn raster_bar(fb: &mut Fb, y: i32, ramp: &[u8]) {
    for (i, &c) in ramp.iter().enumerate() {
        fb.hline(0, W - 1, y + i as i32, c);
    }
}

/// Chrome: sky above the horizon line, sunset below it.
const CHROME: [u8; 42] = [
    WHITE, WHITE, WHITE, LGREY, LGREY, LGREY, GREY, GREY, GREY, LGREY, LGREY, WHITE, WHITE, LGREY,
    GREY, DGREY, GREY, LGREY, WHITE, WHITE, BLACK, PURPLE, BROWN, RED, RED, RED, LRED, LRED, LRED,
    RED, RED, RED, BROWN, BROWN, RED, LRED, LRED, RED, BROWN, BROWN, PURPLE, PURPLE,
];

/// The NIRUX logo: chrome blocks with a bevel, a drop shadow, a gentle
/// wave and a glint that sweeps across now and then.
pub fn logo(fb: &mut Fb, y0: i32, t: u32) {
    let a = crate::art::get();
    let rows = &a.logo;
    let cols = rows[0].len() as i32;
    let (bw, bh) = (4, 6);
    let x0 = (W - cols * bw) / 2;
    let filled = |r: i32, c: i32| {
        r >= 0
            && c >= 0
            && (r as usize) < rows.len()
            && (c as usize) < rows[0].len()
            && rows[r as usize].as_bytes()[c as usize] == b'#'
    };
    let glint = (t % 300) as i32 * 2 - 40;
    for pass in 0..2 {
        for r in 0..rows.len() as i32 {
            for py in 0..bh {
                let ly = r * bh + py;
                let y = y0 + ly;
                let wave = ((r as f32 * 0.7 + t as f32 * 0.05).sin() * 2.0).round() as i32;
                for c in 0..cols {
                    if !filled(r, c) {
                        continue;
                    }
                    for px in 0..bw {
                        let x = x0 + c * bw + px + wave;
                        if pass == 0 {
                            fb.rect(x - 1, y - 1, 3, 3, BLACK);
                            fb.set(x + 3, y + 3, BLUE);
                            continue;
                        }
                        let mut col = CHROME[(ly as usize).min(CHROME.len() - 1)];
                        let lx = c * bw + px;
                        let g = lx - ly / 2 - glint;
                        if (0..4).contains(&g) {
                            col = WHITE;
                        }
                        if (px == bw - 1 && !filled(r, c + 1))
                            || (py == bh - 1 && !filled(r + 1, c))
                        {
                            col = BLUE;
                        } else if ((px == 0 && !filled(r, c - 1)) || (py == 0 && !filled(r - 1, c)))
                            && col != BLACK
                        {
                            col = WHITE;
                        }
                        fb.set(x, y, col);
                    }
                }
            }
        }
    }
}

fn scroller(fb: &mut Fb, y: i32, t: u32) {
    let chars: Vec<char> = SCROLL.chars().collect();
    let total = chars.len() as i32 * 8;
    let off = (t as i32 * 2) % total;
    let rainbow = [
        WHITE, YELLOW, LGREEN, CYAN, LBLUE, PURPLE, LRED, ORANGE, YELLOW,
    ];
    let first = off / 8;
    for i in 0..42 {
        let ci = (first + i) as usize % chars.len();
        let x = i * 8 - off % 8;
        let wy = ((x as f32 * 0.045 + t as f32 * 0.07).sin() * 5.0) as i32;
        let c = rainbow[((x / 16 + t as i32 / 6).rem_euclid(rainbow.len() as i32)) as usize];
        fb.char(x + 1, y + wy + 1, chars[ci], BLUE);
        fb.char(x, y + wy, chars[ci], c);
    }
}

fn menu_item(fb: &mut Fb, y: i32, s: &str, selected: bool, t: u32) {
    if selected {
        let ramp = [BLUE, LBLUE, BLUE];
        for (i, &c) in ramp.iter().enumerate() {
            fb.hline(60, W - 61, y - 2 + i as i32 * 4, c);
        }
        fb.rect(60, y - 1, W - 120, 9, BLUE);
        fb.hline(60, W - 61, y - 2, LBLUE);
        fb.hline(60, W - 61, y + 8, LBLUE);
        let w = text_w(s);
        let x = (W - w) / 2;
        fb.text_sh(
            x,
            y,
            s,
            if t % 20 < 14 { THEME_ACCENT } else { WHITE },
            BLACK,
        );
        let bob = ((t / 6) % 3) as i32;
        fb.char(x - 14 - bob, y, '>', YELLOW);
        fb.char(x + w + 6 + bob, y, '<', YELLOW);
    } else {
        fb.text_center_sh(y, s, THEME_FG, DGREY);
    }
}

/// Keep only what the 8x8 font can draw.
fn printable(s: &str, max: usize) -> String {
    s.to_ascii_uppercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || " .,:-+/()'%".contains(c) {
                c
            } else {
                ' '
            }
        })
        .take(max)
        .collect()
}

/// A gamepad, drawn in C64 colours, with the fire and special buttons lit.
fn pad_picture(fb: &mut Fb, cx: i32, cy: i32, t: u32) {
    // Body and grips.
    fb.disc(cx - 34, cy + 6, 14, GREY);
    fb.disc(cx + 34, cy + 6, 14, GREY);
    fb.rect(cx - 36, cy - 12, 72, 22, GREY);
    fb.disc(cx - 34, cy - 2, 12, GREY);
    fb.disc(cx + 34, cy - 2, 12, GREY);
    fb.hline(cx - 34, cx + 34, cy - 13, LGREY);
    // D-pad.
    fb.rect(cx - 41, cy - 7, 14, 4, BLACK);
    fb.rect(cx - 36, cy - 12, 4, 14, BLACK);
    // Sticks.
    fb.disc(cx - 16, cy + 6, 5, DGREY);
    fb.disc(cx + 16, cy + 6, 5, DGREY);
    fb.disc(cx - 16, cy + 6, 3, BLACK);
    fb.disc(cx + 16, cy + 6, 3, BLACK);
    // Start and select.
    fb.rect(cx - 9, cy - 8, 6, 2, DGREY);
    fb.rect(cx + 4, cy - 8, 6, 2, DGREY);
    // Face buttons: south fires, east is special.
    let blink = t % 30 < 15;
    fb.disc(cx + 34, cy + 1, 3, if blink { LGREEN } else { GREEN });
    fb.disc(cx + 41, cy - 6, 3, if !blink { LRED } else { RED });
    fb.disc(cx + 27, cy - 6, 3, LBLUE);
    fb.disc(cx + 34, cy - 13, 3, YELLOW);
}

fn options(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    raster_bar(fb, 14, &RAMP_GREEN);
    fb.text_big_center(26, "OPTIONS", 2, WHITE, Some(GREEN));
    let c = &g.cfg;
    let on = |b: bool| if b { "ON" } else { "OFF" };
    let bar = |v: u8| {
        let mut s = String::new();
        for i in 0..10 {
            s.push(if i < v { '#' } else { '-' });
        }
        s
    };
    let items = [
        format!("CRT SCANLINES   {:>3}", on(c.crt)),
        format!("FULLSCREEN      {:>3}", on(c.fullscreen)),
        format!("MUSIC  {}", bar(c.music)),
        format!("EFFECTS {}", bar(c.sfx)),
        format!("ECHO            {:>3}", on(c.echo)),
        "BACK".to_string(),
    ];
    for (i, s) in items.iter().enumerate() {
        menu_item(fb, 64 + i as i32 * 16, s, g.sel == i, t);
    }
    fb.text_center(170, "LEFT AND RIGHT CHANGE A SETTING", THEME_MUTED);
    fb.text_center(182, "F11 FULLSCREEN   M MUTE", DGREY);
}

pub fn scores(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, -0.5);
        s.draw(fb, t);
    }
    raster_bar(fb, 10, &RAMP_FIRE);
    fb.text_big_center(22, "HALL OF FAME", 2, YELLOW, Some(RED));
    fb.text(40, 46, "RANK  NAME   SCORE  DEPTH", GREY);
    let ramp = [
        WHITE, YELLOW, LGREEN, CYAN, LBLUE, PURPLE, LRED, ORANGE, YELLOW, LGREEN,
    ];
    for (i, s) in g.save.scores.iter().enumerate() {
        let y = 58 + i as i32 * 11;
        let mine = g.last_place == Some(i) && t % 20 < 12;
        let c = if mine {
            WHITE
        } else {
            ramp[(i + t as usize / 8) % ramp.len()]
        };
        let line = format!(
            "{:>2}.   {:<3}  {:07}   {:>2}  {}",
            i + 1,
            s.name,
            s.score,
            s.sector,
            &s.difficulty.name()[..1]
        );
        fb.text_sh(40, y, &line, c, DGREY);
    }
    fb.text_center(176, "E EASY  N NORMAL  H HARD", DGREY);
    if t % 40 < 26 {
        fb.text_center(188, "PRESS FIRE", WHITE);
    }
}

fn over(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    for i in 0..4 {
        let y = 60 + i * 22 + ((t as f32 * 0.05 + i as f32).sin() * 6.0) as i32;
        raster_bar(fb, y, &RAMP_FIRE);
    }
    fb.rect(0, 70, W, 50, BLACK);
    let k = t.min(50) as i32;
    fb.text_big_center(
        78 - (50 - k),
        "GAME",
        3,
        if t % 8 < 4 { LRED } else { RED },
        Some(BROWN),
    );
    fb.text_big_center(
        78 + 26 + (50 - k),
        "OVER",
        3,
        if t % 8 < 4 { LRED } else { RED },
        Some(BROWN),
    );
    if t > 60 {
        fb.text_center_sh(150, &format!("SCORE {:07}", g.stats.score), WHITE, DGREY);
        fb.text_center(164, &format!("CHAMBER {}", g.lvl + 1), GREY);
    }
}

fn entry(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    raster_bar(fb, 18, &RAMP_PURPLE);
    fb.text_big_center(34, "NEW HIGH SCORE", 2, WHITE, Some(PURPLE));
    fb.text_center(62, &format!("{:07}", g.stats.score), YELLOW);
    fb.text_center(80, "ENTER YOUR NAME", LGREY);
    let x0 = W / 2 - 3 * 24 / 2 - 8;
    for i in 0..3 {
        let x = x0 + i as i32 * 32;
        let c = g.entry[i] as char;
        let sel = g.entry_pos == i;
        if sel {
            fb.rect(x - 2, 98, 28, 30, BLUE);
        }
        let col = if sel && t % 16 < 8 { YELLOW } else { WHITE };
        fb.text_big(x + 1, 102, &c.to_string(), 3, col);
        fb.hline(x, x + 23, 128, if sel { CYAN } else { GREY });
    }
    fb.text_center(150, "UP AND DOWN PICK A LETTER", GREY);
    fb.text_center(162, "FIRE NEXT   ENTER DONE", GREY);
}

fn title(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, -0.4);
        s.draw(fb, t);
    }
    falling_shards(fb, t, 18, 0, H);
    // Three copper bars swinging behind the logo.
    let ramps: [&[u8]; 3] = [&RAMP_GREEN, &RAMP_FIRE, &RAMP_GREEN];
    for (i, r) in ramps.iter().enumerate() {
        let y = 30 + ((t as f32 * 0.035 + i as f32 * 2.1).sin() * 20.0) as i32;
        raster_bar(fb, y, r);
    }
    logo(fb, 12, t);
    fb.text_center_sh(
        58,
        "CHAMBERS OF DOOM",
        if t % 300 < 4 { WHITE } else { LRED },
        RED,
    );
    let items = [
        "START GAME".to_string(),
        "CHAMBER SELECT".to_string(),
        "YOUR CHAMBERS".to_string(),
        "CHAMBER EDITOR".to_string(),
        format!("DIFFICULTY  {}", g.cfg.difficulty.name()),
        "CONTROLS".to_string(),
        "OPTIONS".to_string(),
        "HIGH SCORES".to_string(),
        "QUIT".to_string(),
    ];
    for (i, s) in items.iter().enumerate() {
        menu_item(fb, 72 + i as i32 * 11, s, g.sel == i, t);
    }
    for (i, &c) in [GREEN, BLACK, LGREEN, BLACK, GREEN, GREEN]
        .iter()
        .enumerate()
    {
        fb.hline(0, W - 1, 173 + i as i32 * 2, c);
    }
    // The hero keeps watch beside the menu.
    let glow = if t % 400 < 6 { 0.5 } else { 1.0 };
    crate::hero::draw(fb, 284, 112, 11.0, t, glow);
    if g.veteran {
        fb.text(4, 136, "WELCOME", LGREEN);
        fb.text(4, 146, "BACK", LGREEN);
    }
    scroller(fb, 184, t);
    fb.text(W - text_w(VERSION) - 16, 164, &format!("V{VERSION}"), DGREY);
    fb.text(8, 164, &format!("HI {:07}", g.hi()), DGREY);
}

fn select(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.5, 0.0);
        s.draw(fb, t);
    }
    raster_bar(fb, 6, &RAMP_GREEN);
    fb.text_big_center(16, "CHAMBER SELECT", 2, WHITE, Some(GREEN));
    let reached = g.save.best_reached() as usize;
    for i in 0..LEVELS {
        let c = chamber::builtin(i);
        let y = 38 + i as i32 * 12;
        let open = i < reached;
        let sel = g.sel == i;
        if sel {
            fb.rect(14, y - 2, W - 28, 11, if open { BLUE } else { DGREY });
            fb.frame(14, y - 2, W - 28, 11, if t % 16 < 8 { LBLUE } else { CYAN });
        }
        fb.rect(18, y - 1, 17, 9, super::look_border(&c.look));
        fb.text(19, y, &format!("{:02}", i + 1), WHITE);
        if open {
            let col = if sel { THEME_ACCENT } else { WHITE };
            fb.text_sh(42, y, &c.name, col, BLACK);
            let size = format!("{}X{}", c.w, c.h);
            fb.text(
                W - 20 - text_w(&size),
                y,
                &size,
                if sel { CYAN } else { GREY },
            );
        } else {
            fb.text(42, y, "SEALED", DGREY);
        }
    }
    menu_item(fb, 38 + LEVELS as i32 * 12 + 2, "BACK", g.sel == LEVELS, t);
    if g.sel < LEVELS {
        if g.sel < reached {
            let c = chamber::builtin(g.sel);
            let s = format!(
                "{} BITS  {} SECONDS",
                c.quota(g.cfg.difficulty),
                c.time(g.cfg.difficulty)
            );
            fb.text_center(176, &s, CYAN);
        } else {
            fb.text_center(176, "CLEAR THE CHAMBER BEFORE TO OPEN IT", GREY);
        }
    }
    fb.text_center(
        188,
        &format!("DIFFICULTY {}", g.cfg.difficulty.name()),
        GREY,
    );
}

/// "Your chambers": what the editor saved.
fn custom(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(-0.4, 0.0);
        s.draw(fb, t);
    }
    raster_bar(fb, 6, &RAMP_BLUE);
    fb.text_big_center(16, "YOUR CHAMBERS", 2, WHITE, Some(BLUE));
    let n = g.custom.len();
    if n == 0 {
        fb.text_center(70, "NO CHAMBERS YET.", LGREY);
        fb.text_center(84, "BUILD ONE IN THE CHAMBER EDITOR:", LGREY);
        fb.text_center(98, "IT SAVES THEM HERE.", LGREY);
    }
    let rows = 10usize;
    let first = g.sel.saturating_sub(rows - 1).min(n.saturating_sub(rows));
    for (k, (p, c)) in g.custom.iter().enumerate().skip(first).take(rows) {
        let y = 40 + (k - first) as i32 * 12;
        let sel = g.sel == k;
        let (name, info, ok) = match c {
            Ok(c) => {
                let bad = c.validate();
                (
                    c.name.clone(),
                    if bad.is_empty() {
                        format!("{}X{}", c.w, c.h)
                    } else {
                        "UNFINISHED".to_string()
                    },
                    bad.is_empty(),
                )
            }
            Err(_) => (
                p.file_stem()
                    .map(|s| s.to_string_lossy().to_ascii_uppercase())
                    .unwrap_or_default(),
                "BROKEN".to_string(),
                false,
            ),
        };
        if sel {
            fb.rect(14, y - 2, W - 28, 11, if ok { BLUE } else { DGREY });
            fb.frame(14, y - 2, W - 28, 11, if t % 16 < 8 { LBLUE } else { CYAN });
        }
        let name = printable(&name, 24);
        fb.text_sh(22, y, &name, if sel { THEME_ACCENT } else { WHITE }, BLACK);
        fb.text(
            W - 20 - text_w(&info),
            y,
            &info,
            if ok { GREY } else { LRED },
        );
    }
    menu_item(fb, 40 + rows as i32 * 12 + 4, "BACK", g.sel >= n, t);
    if let Some((p, c)) = g.custom.get(g.sel) {
        let msg = match c {
            Ok(c) => c.validate().first().cloned().unwrap_or_else(|| {
                format!(
                    "{} BITS  {} SECONDS",
                    c.quota(g.cfg.difficulty),
                    c.time(g.cfg.difficulty)
                )
            }),
            Err(e) => printable(e, 38),
        };
        fb.text_center(172, &printable(&msg, 38), CYAN);
        let f = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        fb.text_center(162, &printable(&f, 38), DGREY);
    }
    fb.text_center(188, "FIRE PLAYS   SHIFT EDITS   ESC BACK", GREY);
}

fn controls(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    raster_bar(fb, 4, &RAMP_GREEN);
    fb.text_big_center(14, "CONTROLS", 2, WHITE, Some(GREEN));
    pad_picture(fb, 160, 50, t);
    fb.text(198, 62, "TAKE", LGREEN);
    fb.line(195, 64, 194, 52, GREEN);
    let rows: [(&str, &str, &str); 8] = [
        ("MOVE, DIG", "ARROWS WASD", "STICK D-PAD"),
        ("TAKE IN PLACE", "CTRL X SPACE", "A B + DIR"),
        ("", "+ A DIRECTION", ""),
        ("PAUSE", "ESC P", "START"),
        ("RESTART", "IN THE PAUSE MENU", ""),
        ("BACK", "ESC", "SELECT"),
        ("CONFIRM", "ENTER", "A START"),
        ("SCREEN", "F11, M MUTES", ""),
    ];
    fb.text(4, 76, "ACTION", GREY);
    fb.text(116, 76, "KEYBOARD", GREY);
    fb.text(232, 76, "GAMEPAD", GREY);
    fb.hline(4, W - 5, 85, DGREY);
    for (i, (a, k, p)) in rows.iter().enumerate() {
        let y = 89 + i as i32 * 9;
        fb.text(4, y, a, YELLOW);
        fb.text(116, y, k, WHITE);
        fb.text(232, y, p, CYAN);
    }
    let pad = match &g.pad {
        crate::pad::Status::Connected(n) => (format!("PAD: {}", printable(n, 34)), LGREEN),
        crate::pad::Status::NotReadable(_) => {
            ("PAD FOUND, NOT READABLE: CHECK PERMISSIONS".into(), LRED)
        }
        crate::pad::Status::None => ("NO GAMEPAD FOUND (PLUG ONE IN ANY TIME)".into(), GREY),
    };
    fb.text_center(164, &printable(&pad.0, 40), pad.1);
    let hint = if (t / 180) % 2 == 0 {
        "A TAP MOVES ONE TILE, HOLD TO KEEP GOING"
    } else {
        "HOLD AGAINST A BLOCK TO PUSH IT"
    };
    fb.text_center(176, hint, LGREY);
    if t % 40 < 28 {
        fb.text_center(188, "PRESS FIRE TO GO BACK", WHITE);
    }
}

/// Before a chamber: its number and name, the ten shards of ECHO, and
/// what ECHO (or the Static, or the Reaper) has to say, typed out.
fn brief(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    let c = g.chamber();
    let n = g.chamber_no();
    let border = super::look_border(&c.look);
    let ramp: &[u8] = match n {
        0 => &RAMP_BLUE,
        1..=3 => &RAMP_GREEN,
        4..=6 => &RAMP_FIRE,
        _ => &RAMP_PURPLE,
    };
    for i in 0..6 {
        let y = ((t as i32 * 2 + i * 40) % 260) - 30;
        raster_bar(fb, y, ramp);
    }
    fb.rect(0, 24, W, 168, BLACK);
    fb.hline(0, W - 1, 24, border);
    fb.hline(0, W - 1, 191, border);
    let show = t.min(50) as i32;
    let head = if n > 0 {
        format!("CHAMBER {n}")
    } else {
        "YOUR CHAMBER".to_string()
    };
    let x = W / 2 - text_w(&head);
    fb.text_big(x - (50 - show) * 7 + 2, 30 + 2, &head, 2, border);
    fb.text_big(x - (50 - show) * 7, 30, &head, 2, WHITE);
    if t > 20 {
        fb.text_center_sh(52, &c.name, YELLOW, ORANGE);
        let info = format!(
            "{} BITS  {} SECONDS  {}X{}",
            c.quota(g.diff),
            c.time(g.diff),
            c.w,
            c.h
        );
        fb.text_center(63, &info, CYAN);
    }
    // ECHO's shards: lit for every one brought back.
    if n > 0 {
        let have = n - 1;
        for i in 0..LEVELS {
            let sx = 160 - LEVELS as i32 * 9 + i as i32 * 18 + 4;
            let lit = i < have;
            let cur = i == have && t % 20 < 12;
            let (a, b) = if lit {
                (LGREEN, WHITE)
            } else if cur {
                (GREEN, LGREEN)
            } else {
                (DGREY, GREY)
            };
            for dy in 0..9 {
                let w = [0, 1, 1, 2, 2, 2, 1, 1, 0][dy as usize];
                fb.hline(sx - w, sx + w, 74 + dy, a);
            }
            fb.set(sx, 76, b);
        }
    }
    // The voices, typed two frames a character.
    let mut lines: Vec<(&str, u8, &str)> = Vec::new();
    for l in &c.echo {
        lines.push(("ECHO:", LGREEN, l));
    }
    for l in &c.static_says {
        lines.push(("STATIC:", LRED, l));
    }
    for l in &c.reaper {
        lines.push(("REAPER:", GREY, l));
    }
    let mut k = (t as usize).saturating_sub(40) / 2;
    let mut y = 92;
    let mut last = "";
    for (who, col, l) in &lines {
        if k == 0 {
            break;
        }
        if *who != last {
            if !last.is_empty() {
                y += 4;
            }
            let c = if *who == "ECHO:" && t % 24 >= 16 {
                GREEN
            } else {
                *col
            };
            fb.text(8, y, who, c);
            last = who;
        }
        let x0 = 8 + 8 * 8;
        let shown: String = l.chars().take(k).collect();
        if *who == "ECHO:" {
            noisy_text(fb, x0, y, &shown, LGREEN, t);
        } else {
            fb.text(x0, y, &shown, *col);
        }
        k = k.saturating_sub(l.len() + 6);
        y += 10;
    }
    if !c.static_says.is_empty() && t % 90 < 30 {
        static_rows(fb, t, 3, 26, 148);
    }
    if t > 120 {
        for (i, l) in c.tip.iter().enumerate() {
            fb.text_center(140 + i as i32 * 10, &printable(l, 39), LGREY);
        }
    }
    if t > 50 && t % 30 < 20 {
        fb.text_center_sh(166, "PRESS FIRE TO DIG", WHITE, border);
    }
    fb.text_center(
        179,
        &format!("SCARF {}   {}", g.stats.lives, g.diff.name()),
        GREY,
    );
}

/// The prologue: the hero's portrait under a slow raster sky and falling
/// shards, the story typed out page by page; the Static tears the
/// picture on its page.
fn story(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    let p = g.page.min(STORY_PAGES - 1);
    let pt = g.page_t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, 0.3);
        s.draw(fb, t);
    }
    for i in 0..3 {
        let y = 70 + ((t as f32 * 0.02 + i as f32 * 2.1).sin() * 16.0) as i32;
        let ramp: &[u8] = if p == 2 { &RAMP_FIRE } else { &RAMP_GREEN };
        raster_bar(fb, y, ramp);
    }
    if p == 3 {
        logo(fb, 14, t);
        fb.text_center_sh(60, "CHAMBERS OF DOOM", LRED, RED);
        crate::hero::draw(fb, 160, 82, 11.0, t, 1.0);
    } else {
        // Asleep on the first page until ECHO falls silent: then the
        // visor lights.
        let glow = if p == 0 {
            (pt as f32 / 120.0).min(1.0)
        } else {
            1.0
        };
        crate::hero::draw(fb, 160, 46, 24.0, t, glow);
    }
    if p == 1 || p == 3 {
        falling_shards(fb, t, 30, 0, 100);
    }
    if p == 2 {
        static_rows(fb, t, 6 + (pt / 20).min(14), 4, 96);
    }
    if g.veteran && p == 0 && t % 80 < 64 {
        fb.text_center_sh(4, "WELCOME BACK, NIRUX", LGREEN, GREEN);
    }
    let lines = STORY[p];
    let mut left = pt as usize / 2;
    let y0 = 106;
    fb.rect(0, y0 - 6, W, 76, BLACK);
    fb.hline(0, W - 1, y0 - 6, DGREY);
    fb.hline(0, W - 1, y0 + 69, DGREY);
    for (i, l) in lines.iter().enumerate() {
        let n = left.min(l.len());
        let y = y0 + i as i32 * 11;
        let x = (W - text_w(l)) / 2;
        let c = if p == 2 && i >= 2 {
            LRED
        } else if p == 0 && i == 3 {
            LGREEN
        } else if p == 3 {
            WHITE
        } else {
            LGREY
        };
        fb.text(x, y, &l[..n], c);
        if n < l.len() {
            if n > 0 || left > 0 {
                fb.rect(
                    x + text_w(&l[..n]),
                    y,
                    7,
                    7,
                    if t % 16 < 8 { LGREEN } else { BLACK },
                );
            }
            break;
        }
        left -= n + 4.min(left - n);
    }
    if t % 60 < 44 {
        let s = if g.story_attract {
            "PRESS FIRE"
        } else {
            "FIRE: NEXT    ESC: SKIP"
        };
        fb.text_center(188, s, DGREY);
    }
}

const DARK: [u8; 16] = [0, 12, 9, 6, 6, 9, 0, 8, 9, 0, 2, 0, 11, 5, 6, 11];

fn pause(g: &Game, fb: &mut Fb) {
    if let Some(p) = &g.play {
        p.draw(fb, &g.stats, g.hi());
    }
    fb.remap(0, 16, W, H - 16, &DARK);
    fb.remap(0, 16, W, H - 16, &DARK);
    raster_bar(fb, 46, &RAMP_GREY);
    fb.rect(0, 49, W, 1, WHITE);
    fb.text_big_center(56, "PAUSED", 3, WHITE, Some(BLUE));
    if let Some(p) = &g.play {
        let pc = (p.progress() * 100.0) as u32;
        let s = format!("{}  {}% OF THE BITS", p.ch.name, pc);
        fb.text_center(160, &printable(&s, 39), LGREY);
    }
    menu_item(fb, 94, "CONTINUE", g.sel == 0, g.t);
    menu_item(fb, 107, "RESTART CHAMBER", g.sel == 1, g.t);
    menu_item(fb, 120, "CONTROLS", g.sel == 2, g.t);
    let q = match g.run {
        Run::Test(_) => "BACK TO THE EDITOR",
        Run::Custom(_) => "BACK TO YOUR CHAMBERS",
        Run::Main => "QUIT TO TITLE",
    };
    menu_item(fb, 133, q, g.sel == 3, g.t);
    if g.sel == 1 {
        fb.text_center(148, "IT COSTS A PIECE OF THE SCARF", LRED);
    }
}

fn clear(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    let n = g.chamber_no();
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, -1.2);
        s.draw(fb, t);
    }
    for i in 0..3 {
        let y = 12 + ((t as f32 * 0.04 + i as f32 * 2.0).sin() * 8.0) as i32;
        raster_bar(fb, y, &RAMP_GREEN);
        let y = 187 + ((t as f32 * 0.05 + i as f32 * 2.0).sin() * 4.0) as i32;
        raster_bar(fb, y, &RAMP_BLUE);
    }
    // NIRUX holds up the shard.
    crate::hero::tiny(
        fb,
        160,
        170,
        crate::hero::Tiny::Cheer,
        1,
        t,
        g.stats.lives.clamp(0, 3) as u8,
    );
    let glow = if t % 12 < 6 { WHITE } else { LGREEN };
    for dy in 0..7 {
        let w = [0, 1, 1, 2, 1, 1, 0][dy as usize];
        fb.hline(
            160 + 1 - w,
            160 + 1 + w,
            146 + dy,
            if dy == 2 { glow } else { LGREEN },
        );
    }
    fb.hline(0, W - 1, 171, DGREY);
    let head = if n > 0 {
        format!("CHAMBER {n}")
    } else {
        "YOUR CHAMBER".to_string()
    };
    fb.text_big_center(30, &head, 2, WHITE, Some(GREEN));
    fb.text_big_center(
        48,
        "CLEAR",
        3,
        if t % 12 < 6 { YELLOW } else { WHITE },
        Some(ORANGE),
    );
    if n > 0 && t > 10 {
        let s = format!("SHARD {n} OF {LEVELS} RECOVERED");
        fb.text_center_sh(76, &s, LGREEN, GREEN);
    }
    let [bits, time, shard, clean] = g.tally;
    let line = |fb: &mut Fb, y: i32, a: &str, b: String, c: u8| {
        fb.text(40, y, a, LGREY);
        fb.text(W - 40 - text_w(&b), y, &b, c);
    };
    let shown = g.tally_shown;
    let mut acc = 0;
    let mut part = |v: u32| {
        let s = shown.saturating_sub(acc).min(v);
        acc += v;
        s
    };
    if t > 20 {
        line(fb, 90, "BITS TAKEN", bits.to_string(), WHITE);
    }
    let _ = part(0);
    if t > 30 {
        line(fb, 101, "TIME BONUS", part(time).to_string(), YELLOW);
    }
    if t > 40 {
        line(fb, 112, "SHARD BONUS", part(shard).to_string(), LGREEN);
    }
    if t > 50 {
        let s = if clean > 0 {
            part(clean).to_string()
        } else {
            "-".to_string()
        };
        line(fb, 123, "SCARF WHOLE", s, LRED);
    }
    if t > 60 {
        let total = g.stats.score - (time + shard + clean) + shown.min(time + shard + clean);
        line(fb, 136, "SCORE", format!("{total:07}"), WHITE);
    }
    if t > 150 && t % 30 < 20 {
        let s = match g.run {
            Run::Main if g.lvl + 1 < LEVELS => "PRESS FIRE TO GO DEEPER",
            _ => "PRESS FIRE",
        };
        fb.text_center(176, s, CYAN);
    }
}

const CREDITS: &[&str] = &[
    "NIRUX III",
    "",
    "CHAMBERS OF DOOM",
    "AN ORIGINAL GAME",
    "FOR THE NIRUX DESKTOP",
    "",
    "* STARRING *",
    "NIRUX, THE GUARDIAN",
    "ECHO, THE VOICE OF THE CORE",
    "THE REAPER",
    "AND THE STATIC",
    "",
    "* DEEP STORAGE *",
    "THE SILENT BANK",
    "LOOSE MEMORY",
    "THE ORPHANAGE",
    "DAEMON VAULT",
    "WHERE THE NOISE BEGINS",
    "THE TRANSCODER",
    "THE DARK BANKS",
    "THE CRON HALL",
    "THE FORK GARDEN",
    "THE STATIC ITSELF",
    "",
    "* THE SOUNDTRACK *",
    "CHAMBERS OF DOOM",
    "DEEP STORAGE  DIG",
    "FALLING MEMORY  ECHOES",
    "VISOR LIGHT  CRON",
    "THE STATIC  A SHARD",
    "WHOLE",
    "",
    "PLAYED LIVE BY A",
    "THREE VOICE SYNTHESISER",
    "WRITTEN FOR NIRUX",
    "",
    "* MADE WITH *",
    "RUST, X11 AND",
    "THE 16 COLOURS OF 1982",
    "",
    "",
    "THANK YOU FOR PLAYING",
    "",
    "",
    "THE GUARDIAN RESTS.",
    "",
    "NIRUX WILL",
    "RETURN",
];

/// How far the credits scroll before they stop.
pub fn credits_stop() -> i32 {
    H + (CREDITS.len() as i32 - 2) * 14 - 92
}

/// The ending: the last shard comes home, the shards gather into ECHO
/// whole again, the Static falls back, and the credits roll.
fn victory(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, 0.6);
        s.draw(fb, t);
    }
    if t < 900 {
        let ramps: [&[u8]; 3] = [&RAMP_GREEN, &RAMP_BLUE, &RAMP_GREEN];
        for (i, r) in ramps.iter().enumerate() {
            let y = 16 + ((t as f32 * 0.05 + i as f32 * 2.1).sin() * 10.0) as i32;
            raster_bar(fb, y, r);
        }
        // The ten shards fly together into one light.
        let k = (t as f32 / 240.0).min(1.0);
        let (cx, cy) = (160.0, 52.0);
        for i in 0..LEVELS {
            let a = i as f32 * std::f32::consts::TAU / LEVELS as f32 + t as f32 * 0.02;
            let r = 70.0 * (1.0 - k) + 10.0;
            let (x, y) = (cx + a.cos() * r, cy + a.sin() * r * 0.5);
            for dy in 0..7 {
                let w = [0, 1, 1, 2, 1, 1, 0][dy as usize];
                fb.hline(x as i32 - w, x as i32 + w, y as i32 + dy - 3, LGREEN);
            }
            fb.set(x as i32, y as i32 - 1, WHITE);
        }
        if k >= 1.0 {
            let r = 12 + ((t as f32 * 0.1).sin() * 2.0) as i32;
            fb.disc(160, 52, r, GREEN);
            fb.disc(160, 52, r - 4, LGREEN);
            fb.disc(160, 52, r - 8, WHITE);
        }
        if t < 200 {
            static_rows(fb, t, (200 - t) / 12, 0, 100);
        }
        let score = format!("FINAL SCORE {:07}", g.stats.score);
        let lines = [
            "THE LAST SHARD IS HOME.",
            "THE STATIC FALLS BACK INTO",
            "THE NOISE OUTSIDE EVERYTHING.",
            "",
            "ECHO: I AM WHOLE, NIRUX.",
            "ECHO: COME HOME.",
            "",
            &score,
        ];
        for (i, l) in lines.iter().enumerate() {
            if t as usize > 240 + i * 40 {
                let c = if i == 0 {
                    [YELLOW, WHITE, CYAN][(t as usize / 6) % 3]
                } else if l.starts_with("ECHO:") {
                    LGREEN
                } else {
                    LGREY
                };
                fb.text_center(88 + i as i32 * 10, l, c);
            }
        }
        // NIRUX climbs out of the dark.
        let x = (t as i32) % (W + 80) - 40;
        fb.hline(0, W - 1, 186, DGREY);
        crate::hero::tiny(
            fb,
            x,
            186,
            crate::hero::Tiny::Walk((t as f32 * 0.05) % 1.0),
            1,
            t,
            g.stats.lives.clamp(1, 3) as u8,
        );
        return;
    }
    let k = ((t - 900) as i32 / 2).min(credits_stop());
    let last = CREDITS.len() - 2;
    for (i, l) in CREDITS.iter().enumerate() {
        let y = H + i as i32 * 14 - k;
        if !(-8..H).contains(&y) {
            continue;
        }
        if i == last {
            fb.text_big_center(y - 4, l, 2, LGREEN, Some(GREEN));
        } else if i == last + 1 {
            fb.text_center_sh(y + 2, l, if t % 40 < 30 { GREEN } else { LGREEN }, BLACK);
        } else if i == 0 {
            fb.text_big_center(
                y - 4,
                l,
                2,
                [YELLOW, WHITE, CYAN, LGREEN][(t as usize / 8) % 4],
                Some(BLUE),
            );
        } else {
            let c = if l.starts_with('*') { LGREEN } else { LGREY };
            fb.text_center(y, l, c);
        }
    }
    for i in 0..3 {
        let y = 4 + ((t as f32 * 0.04 + i as f32 * 2.0).sin() * 3.0) as i32;
        raster_bar(fb, y, &RAMP_GREEN);
        raster_bar(fb, H - 11 + i % 2, &RAMP_BLUE);
    }
}

/// A chamber drawn small, a pixel or two a tile: for the editor and lists.
pub fn minimap(fb: &mut Fb, c: &Chamber, x: i32, y: i32, k: i32) {
    for cy in 0..c.h {
        for cx in 0..c.w {
            let col = match c.at(cx, cy) {
                b'W' => GREY,
                b'#' => super::look_border(&c.look),
                b'.' => BROWN,
                b'o' => LGREY,
                b'*' => LGREEN,
                b'P' => WHITE,
                b'X' => YELLOW,
                b'q' | b'Q' => ORANGE,
                b'd' | b'D' => PURPLE,
                b'f' => CYAN,
                b's' => RED,
                b't' => LBLUE,
                b'=' | b'_' => YELLOW,
                b'B' => YELLOW,
                b'1'..=b'9' => CYAN,
                _ => BLACK,
            };
            fb.rect(x + cx as i32 * k, y + cy as i32 * k, k, k, col);
        }
    }
}

pub fn draw(g: &Game, fb: &mut Fb) {
    match g.scr {
        Scr::Title => title(g, fb),
        Scr::Select => select(g, fb),
        Scr::Custom => custom(g, fb),
        Scr::Options => options(g, fb),
        Scr::Scores => scores(g, fb),
        Scr::Brief => brief(g, fb),
        Scr::Play | Scr::Demo => {
            if let Some(p) = &g.play {
                p.draw(fb, &g.stats, g.hi());
            }
            if g.scr == Scr::Demo {
                fb.rect(0, H - 22, W, 12, BLACK);
                if g.t % 40 < 28 {
                    fb.text_center_sh(H - 20, "DEMO   PRESS FIRE TO PLAY", YELLOW, RED);
                }
            }
        }
        Scr::Pause => pause(g, fb),
        Scr::Clear => clear(g, fb),
        Scr::Over => over(g, fb),
        Scr::Entry => entry(g, fb),
        Scr::Victory => victory(g, fb),
        Scr::Controls => controls(g, fb),
        Scr::Story => story(g, fb),
        Scr::Editor => {
            if let Some(e) = &g.editor {
                e.draw(fb, g.t);
            }
        }
    }
}
