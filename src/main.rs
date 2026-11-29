//! NIRUX III - Chambers of Doom: an original Commodore 64 style digging
//! and falling-block puzzle game for the NIRUX desktop, the third NIRUX
//! game. A 320x200 picture in the 16 C64 colours, scaled by whole numbers
//! to any screen with the C64 border around it, a three voice SID-style
//! synthesiser for the music and effects, a 60 Hz frame and a ten tick a
//! second grid simulation underneath.
// Synth voices and tile rows are indexed in step with other arrays.
#![allow(clippy::needless_range_loop)]
mod art;
mod audio;
mod config;
mod fb;
mod font;
mod game;
mod hero;
mod input;
mod music;
mod pad;
mod palette;
mod scale;
mod sfx;
mod sink;
mod songs;
mod synth;
mod video;

use std::time::{Duration, Instant};

const HELP: &str = "NIRUX III - CHAMBERS OF DOOM: an original C64 style digging and
falling-block puzzle game for the NIRUX desktop

Usage: nirux-iii [OPTIONS]

  --windowed            start in a window (default: fullscreen, see config)
  --fullscreen          start fullscreen
  --chamber N           start a game at chamber N (1 to 10)
  --play FILE           play a chamber file
  --edit [FILE]         open the chamber editor (with a chamber file)
  --demo                start in the attract mode
  --snap SCREEN FRAMES FILE
                        write a picture of a screen after FRAMES frames
                        (title, storyN, briefN, chamberN, pause, clear,
                        over, scores, entry, select, custom, controls,
                        options, editor, editor-new, editor-props,
                        editor-help, ending, credits)
  --selftest            play every chamber's recorded solution on every
                        difficulty, no window or sound, and check the menus
                        and the music
  --check FILE          check a chamber file
  --render-wav SONG FILE [SECONDS]
                        render a song to a WAV file (--list-songs names them)
  --list-songs          list the songs
  --version             print the version
  -h, --help            this help

Keys: arrows or WASD dig and move; hold Ctrl, X or Space with a direction
to take without moving; Esc or P pause; Enter start; F11 fullscreen;
M mute.
Settings: $XDG_CONFIG_HOME/nirux-iii/config.toml
Progress and high scores: $XDG_DATA_HOME/nirux-iii/save.toml
Your chambers: $XDG_DATA_HOME/nirux-iii/chambers/";

struct Opts {
    windowed: Option<bool>,
    demo: bool,
    level: Option<usize>,
    play: Option<String>,
    edit: Option<Option<String>>,
    quit_after: Option<f32>,
    show: Option<String>,
}

fn read_chamber(path: &str) -> Result<game::chamber::Chamber, String> {
    let t = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    game::chamber::Chamber::parse(&t).map_err(|e| format!("{path}: {e}"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut o = Opts {
        windowed: None,
        demo: false,
        level: None,
        play: None,
        edit: None,
        quit_after: None,
        show: None,
    };
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-h" | "--help" => {
                println!("{HELP}");
                return;
            }
            "--version" | "-V" => {
                println!("NIRUX III {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--list-songs" => {
                for s in songs::ALL {
                    let song = songs::build(*s);
                    println!("{:<9} {:>5.1} s  {}", s.name(), song.seconds(), s.title());
                }
                return;
            }
            "--render-wav" => {
                let (Some(name), Some(file)) = (args.get(i + 1), args.get(i + 2)) else {
                    eprintln!("usage: --render-wav SONG FILE [SECONDS]");
                    std::process::exit(2);
                };
                let Some(id) = songs::SongId::from_name(name) else {
                    eprintln!("unknown song {name} (try --list-songs)");
                    std::process::exit(2);
                };
                let secs = args.get(i + 3).and_then(|s| s.parse::<f32>().ok());
                match audio::render_wav(id, file, secs) {
                    Ok((peak, rms, s)) => {
                        let db = |x: f32| 20.0 * x.max(1e-9).log10();
                        println!(
                            "{file}: {s:.1} s, peak {:.1} dBFS, rms {:.1} dBFS",
                            db(peak),
                            db(rms)
                        );
                    }
                    Err(e) => {
                        eprintln!("{file}: {e}");
                        std::process::exit(1);
                    }
                }
                return;
            }
            "--snap" => {
                let (Some(scr), Some(n), Some(file)) =
                    (args.get(i + 1), args.get(i + 2), args.get(i + 3))
                else {
                    eprintln!("usage: --snap SCREEN FRAMES FILE.ppm");
                    std::process::exit(2);
                };
                let n: u32 = n.parse().unwrap_or(60);
                std::process::exit(match snap(scr, n, file) {
                    Ok(()) => 0,
                    Err(e) => {
                        eprintln!("{e}");
                        1
                    }
                });
            }
            "--check" => {
                let Some(f) = args.get(i + 1) else {
                    eprintln!("usage: --check FILE");
                    std::process::exit(2);
                };
                match read_chamber(f) {
                    Ok(c) => {
                        let p = c.validate();
                        if p.is_empty() {
                            let (bits, _) = c.reachable();
                            println!(
                                "{f}: {} ({}x{}), ready to play, {bits} bits in reach",
                                c.name, c.w, c.h
                            );
                            return;
                        }
                        for l in p {
                            println!("{f}: {}", l.to_ascii_lowercase());
                        }
                        std::process::exit(1);
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                }
            }
            "--solve" => {
                // A development tool: find solutions for a built-in chamber
                // (after its hand-made route in assets/solutions/NN.route).
                let n: usize = args
                    .get(i + 1)
                    .and_then(|s| s.parse().ok())
                    .filter(|n| (1..=game::LEVELS).contains(n))
                    .unwrap_or_else(|| {
                        eprintln!("usage: --solve N [easy|normal|hard]");
                        std::process::exit(2)
                    });
                let route = std::fs::read_to_string(format!("assets/solutions/{n:02}.route"))
                    .unwrap_or_default();
                let only = args.get(i + 2).cloned();
                let mut ok = true;
                for d in [
                    config::Difficulty::Easy,
                    config::Difficulty::Normal,
                    config::Difficulty::Hard,
                ] {
                    if only
                        .as_ref()
                        .is_some_and(|o| *o != d.name().to_ascii_lowercase())
                    {
                        continue;
                    }
                    let c = game::chamber::builtin(n - 1);
                    let t = Instant::now();
                    match game::solver::solve(&c, d, &route, 400_000, true) {
                        Some(cmds) => {
                            let (s, done) = game::solver::replay(&c, d, &cmds);
                            eprintln!(
                                "{} {} ticks ok={} left {}s in {:?}",
                                d.name(),
                                cmds.len(),
                                done,
                                s.seconds_left(),
                                t.elapsed()
                            );
                            println!(
                                "{}: {}",
                                d.name().to_ascii_lowercase(),
                                game::sim::encode(&cmds)
                            );
                        }
                        None => {
                            eprintln!("{}: no solution", d.name());
                            ok = false;
                        }
                    }
                }
                std::process::exit(if ok { 0 } else { 1 });
            }
            "--route" => {
                // A development tool: show a chamber after its route.
                let n: usize = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(1);
                let route = std::fs::read_to_string(format!("assets/solutions/{n:02}.route"))
                    .unwrap_or_default();
                let c = game::chamber::builtin(n.clamp(1, game::LEVELS) - 1);
                match game::solver::follow_route(&c, config::Difficulty::Normal, &route, true) {
                    Ok((s, _, _)) => print!("{}", game::solver::picture(&s)),
                    Err(e) => eprintln!("{e}"),
                }
                return;
            }
            "--icon-svg" => {
                let rows = art::icon_rows();
                let mut out = String::from(
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\" width=\"256\" height=\"256\" shape-rendering=\"crispEdges\">\n<rect width=\"32\" height=\"32\" rx=\"3\" fill=\"#000000\"/>\n",
                );
                for (y, r) in rows.iter().enumerate() {
                    for (x, c) in r.bytes().enumerate() {
                        if let Some(d) = (c as char).to_digit(16) {
                            out += &format!(
                                "<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\" fill=\"#{:06x}\"/>\n",
                                palette::C64[d as usize]
                            );
                        }
                    }
                }
                out += "</svg>\n";
                print!("{out}");
                return;
            }
            "--selftest" => {
                std::process::exit(if selftest(true) { 0 } else { 1 });
            }
            "--windowed" => o.windowed = Some(true),
            "--fullscreen" => o.windowed = Some(false),
            "--demo" => o.demo = true,
            "--chamber" | "--level" => {
                i += 1;
                o.level = args
                    .get(i)
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|n| (1..=game::LEVELS).contains(n));
                if o.level.is_none() {
                    eprintln!("--chamber needs a number from 1 to {}", game::LEVELS);
                    std::process::exit(2);
                }
            }
            "--play" => {
                i += 1;
                o.play = args.get(i).cloned();
                if o.play.is_none() {
                    eprintln!("--play needs a chamber file");
                    std::process::exit(2);
                }
            }
            "--edit" => {
                let f = args.get(i + 1).filter(|s| !s.starts_with("--")).cloned();
                if f.is_some() {
                    i += 1;
                }
                o.edit = Some(f);
            }
            "--show" => {
                i += 1;
                o.show = args.get(i).cloned();
            }
            "--quit-after" => {
                i += 1;
                o.quit_after = args.get(i).and_then(|s| s.parse().ok());
            }
            _ => {
                eprintln!("unknown option {a} (try --help)");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    if let Err(e) = run(o) {
        eprintln!("nirux-iii: {e}");
        std::process::exit(1);
    }
}

fn run(o: Opts) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = config::Config::load();
    if let Some(w) = o.windowed {
        cfg.fullscreen = !w;
    }
    let save = config::Save::load();
    // Read a chamber given on the command line before opening a window.
    let play = match &o.play {
        Some(p) => Some(read_chamber(p)?),
        None => None,
    };
    let edit = match &o.edit {
        Some(Some(p)) => Some(Some((read_chamber(p)?, std::path::PathBuf::from(p)))),
        Some(None) => Some(None),
        None => None,
    };
    let mut vid = video::Video::open(cfg.fullscreen)?;
    let theme = config::theme_colors(vid.root_theme().as_deref());
    let lut = palette::Lut::new(theme);
    let snd = audio::Audio::start(&cfg.audio);
    snd.send(audio::Cmd::Volume {
        music: cfg.music as f32 / 10.0,
        sfx: cfg.sfx as f32 / 10.0,
    });
    snd.send(audio::Cmd::Echo(cfg.echo));
    let mut g = game::Game::new(cfg.clone(), save, true);
    g.veteran = config::earlier_game_cleared();
    if o.demo {
        g.start_attract_demo();
    } else if let Some(l) = o.level {
        g.start_run(l - 1);
    } else if let Some(c) = play {
        let problems = c.validate();
        if !problems.is_empty() {
            return Err(format!("the chamber is not ready: {}", problems.join(", ")).into());
        }
        g.custom = game::chamber::user_chambers();
        g.diff = g.cfg.difficulty;
        g.stats = game::common::Stats::new(g.diff.lives());
        g.run = game::Run::Custom(Box::new(c));
        g.go(game::Scr::Brief);
    } else if let Some(e) = edit {
        let mut ed = game::editor::Editor::new();
        if let Some((c, p)) = e {
            ed.open(c, Some(p));
        }
        g.editor = Some(ed);
        g.go(game::Scr::Editor);
    }
    match o.show.as_deref() {
        Some("controls") => g.go(game::Scr::Controls),
        Some("ending") => g.go(game::Scr::Victory),
        Some("select") => g.go(game::Scr::Select),
        _ => {}
    }
    let mut ctl = input::Controls::new();
    let mut fb = fb::Fb::new();
    let frame = Duration::from_nanos(1_000_000_000 / 60);
    let start = Instant::now();
    let mut next = Instant::now();
    let mut muted = false;
    let mut visible = true;
    let debug = std::env::var_os("NIRUX_DEBUG").is_some();
    let mut prof = [Duration::ZERO; 3];
    let mut prof_n = 0u32;
    let mut mouse = game::Mouse::default();
    loop {
        let p0 = Instant::now();
        let mut keys = Vec::new();
        mouse.pressed = [false; 3];
        mouse.wheel = 0;
        mouse.moved = false;
        for ev in vid.poll()? {
            match ev {
                video::Ev::Key { sym, down } => {
                    if down {
                        keys.push(sym);
                    }
                    if down && sym == input::K_F11 {
                        let fs = !vid.fullscreen;
                        vid.set_fullscreen(fs)?;
                        g.cfg.fullscreen = fs;
                        g.cfg_dirty = true;
                    } else if down && sym == input::K_M && !g.typing {
                        muted = !muted;
                        snd.send(audio::Cmd::Mute(muted));
                    } else if let Some(k) = input::map_key(sym) {
                        if !g.typing || !down {
                            ctl.key(k, down);
                        }
                    }
                }
                video::Ev::Motion { x, y } => {
                    if let Some((px, py)) = vid.to_picture(x, y) {
                        mouse.x = px;
                        mouse.y = py;
                        mouse.on = true;
                        mouse.moved = true;
                    } else {
                        mouse.on = false;
                    }
                }
                video::Ev::Button { b, down, x, y } => {
                    if let Some((px, py)) = vid.to_picture(x, y) {
                        mouse.x = px;
                        mouse.y = py;
                        mouse.on = true;
                    }
                    match b {
                        1..=3 => {
                            let i = match b {
                                1 => 0,
                                2 => 1,
                                _ => 2,
                            };
                            if down && !mouse.held[i] {
                                mouse.pressed[i] = true;
                            }
                            mouse.held[i] = down;
                        }
                        4 if down => mouse.wheel -= 1,
                        5 if down => mouse.wheel += 1,
                        _ => {}
                    }
                }
                video::Ev::Close => g.quit = true,
                video::Ev::Focus(false) => {
                    ctl.release_all();
                    mouse.held = [false; 3];
                    if g.scr == game::Scr::Play {
                        g.scr = game::Scr::Pause;
                        g.sel = 0;
                    }
                }
                video::Ev::Focus(true) => {}
                video::Ev::Visible(v) => {
                    visible = v;
                    if !v && g.scr == game::Scr::Play {
                        g.scr = game::Scr::Pause;
                        g.sel = 0;
                    }
                }
            }
        }
        let inp = ctl.frame();
        if g.pad != ctl.pads.status {
            g.pad = ctl.pads.status.clone();
        }
        g.keys = keys;
        g.mouse = mouse;
        g.update(inp);
        for c in g.take_cmds() {
            snd.send(c);
        }
        if let Some(fs) = g.fullscreen_req.take() {
            vid.set_fullscreen(fs)?;
        }
        if g.quit
            || o.quit_after
                .is_some_and(|s| start.elapsed().as_secs_f32() > s)
        {
            break;
        }
        let p1 = Instant::now();
        if visible {
            g.draw(&mut fb);
        }
        let p2 = Instant::now();
        if visible {
            vid.present(&fb, &lut, g.border(), g.cfg.crt)?;
        }
        if debug {
            prof[0] += p1 - p0;
            prof[1] += p2 - p1;
            prof[2] += p2.elapsed();
            prof_n += 1;
            if prof_n == 300 {
                let ms = |d: Duration| d.as_secs_f64() * 1000.0 / prof_n as f64;
                eprintln!(
                    "frame: events+update {:.3} ms, draw {:.3} ms, present {:.3} ms (window {}x{})",
                    ms(prof[0]),
                    ms(prof[1]),
                    ms(prof[2]),
                    vid.w,
                    vid.h
                );
                prof = [Duration::ZERO; 3];
                prof_n = 0;
            }
        }
        // A fixed 60 Hz step; sleep until the next frame is due.
        next += frame;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else if now - next > Duration::from_millis(100) {
            next = now;
        }
        if !visible {
            std::thread::sleep(Duration::from_millis(30));
        }
    }
    if g.cfg_dirty {
        g.cfg.save();
    }
    Ok(())
}

/// The screens `--snap` knows.
pub const SNAP_SCREENS: &[&str] = &[
    "title",
    "story1",
    "story2",
    "story3",
    "story4",
    "brief1",
    "brief5",
    "brief10",
    "chamber1",
    "chamber3",
    "chamber5",
    "chamber7",
    "chamber10",
    "pause",
    "clear",
    "over",
    "scores",
    "entry",
    "select",
    "custom",
    "controls",
    "options",
    "editor",
    "editor-new",
    "editor-props",
    "editor-help",
    "ending",
    "credits",
];

/// Set up a screen for a picture and step it `frames` times.
fn snap_game(scr: &str, frames: u32) -> Result<game::Game, String> {
    use game::{Game, Scr};
    let save = config::Save {
        reached: [4, 7, 3],
        ..Default::default()
    };
    let mut g = Game::new(config::Config::default(), save, false);
    let num = |p: &str| {
        scr.strip_prefix(p)
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|n| (1..=game::LEVELS).contains(n))
            .map(|n| n - 1)
    };
    let mut script: Option<Vec<game::sim::Cmd>> = None;
    match scr {
        "title" => {}
        "controls" => g.go(Scr::Controls),
        "options" => g.go(Scr::Options),
        "scores" => g.go(Scr::Scores),
        "select" => g.go(Scr::Select),
        "custom" => g.go(Scr::Custom),
        "entry" => {
            g.stats.score = 41250;
            g.go(Scr::Entry);
        }
        "ending" => {
            g.stats.score = 187_350;
            g.go(Scr::Victory);
        }
        "credits" => {
            g.go(Scr::Victory);
            for _ in 0..1200 {
                g.update(input::Input::default());
            }
        }
        "over" => {
            g.start_run(3);
            g.go(Scr::Over);
        }
        "clear" | "pause" => {
            g.start_run(1);
            g.start_chamber();
            let cmds = game::chamber::solution(1, g.diff);
            if scr == "clear" {
                if let Some(p) = g.play.take() {
                    g.play = Some(p.with_script(cmds));
                }
                for _ in 0..(cmds_len(1) * 6 + 120) {
                    g.update(input::Input::default());
                    if g.scr != Scr::Play {
                        break;
                    }
                }
            } else {
                if let Some(p) = g.play.take() {
                    g.play = Some(p.with_script(cmds));
                }
                for _ in 0..300 {
                    g.update(input::Input::default());
                }
                g.scr = Scr::Pause;
                g.sel = 1;
            }
        }
        s if s.starts_with("editor") => {
            let mut e = game::editor::Editor::new();
            if s != "editor-new" {
                e.open(game::chamber::builtin(4), None);
            }
            g.editor = Some(e);
            g.go(Scr::Editor);
            let k = match s {
                "editor-props" => vec![0xffc0],
                "editor-help" => vec![0xffbe],
                _ => vec![],
            };
            g.keys = k;
            g.update(input::Input::default());
            g.keys.clear();
            if s == "editor" {
                for _ in 0..8 {
                    g.update(input::Input {
                        p_right: true,
                        ..Default::default()
                    });
                    g.update(input::Input {
                        p_down: true,
                        ..Default::default()
                    });
                }
            }
        }
        _ => {
            if let Some(p) = scr
                .strip_prefix("story")
                .and_then(|n| n.parse::<usize>().ok())
            {
                g.go(Scr::Story);
                g.page = p.clamp(1, game::screens::STORY_PAGES) - 1;
            } else if let Some(l) = num("brief") {
                g.start_run(l);
            } else if let Some(l) = num("chamber") {
                g.start_run(l);
                g.start_chamber();
                script = Some(game::chamber::solution(l, g.diff));
            } else {
                return Err(format!("unknown screen {scr}"));
            }
        }
    }
    if let Some(s) = script {
        if let Some(p) = g.play.take() {
            g.play = Some(p.with_script(s));
        }
    }
    for _ in 0..frames {
        if g.scr == Scr::Story {
            g.page_t += 1;
            g.t += 1;
        } else {
            g.update(input::Input::default());
        }
        let _ = g.take_cmds();
    }
    Ok(g)
}

fn cmds_len(n: usize) -> u32 {
    game::chamber::solution(n, config::Difficulty::Normal).len() as u32
}

/// Writes a picture of a screen as a PPM, 2x scaled.
fn snap(scr: &str, frames: u32, file: &str) -> std::io::Result<()> {
    let mut fb = fb::Fb::new();
    if scr == "sprites" {
        sprite_sheet(&mut fb, frames);
    } else {
        let g = snap_game(scr, frames).map_err(std::io::Error::other)?;
        g.draw(&mut fb);
    }
    let lut = palette::Lut::new([0xc0c0c0, 0x9ad284, 0x6c6c6c]);
    let (w, h) = (fb::W as usize * 2, fb::H as usize * 2);
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            let c = lut.rgb(fb.px[(y / 2) * fb::W as usize + x / 2]);
            out.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
    }
    std::fs::write(file, out)
}

/// Every tile and every pose of the hero on one sheet, for checking the
/// art (`--snap sprites`).
fn sprite_sheet(fb: &mut fb::Fb, t: u32) {
    use game::sim::{kind_of, TransState};
    use game::tiles::{self, Ctx};
    use hero::Tiny;
    fb.clear(palette::BLACK);
    let poses = [
        Tiny::Stand,
        Tiny::Walk(0.0),
        Tiny::Walk(0.25),
        Tiny::Walk(0.5),
        Tiny::Walk(0.75),
        Tiny::Dig(0, 0.3),
        Tiny::Dig(1, 0.3),
        Tiny::Dig(1, 0.8),
        Tiny::Dig(2, 0.3),
        Tiny::Push(0.3),
        Tiny::Cheer,
    ];
    for (i, p) in poses.iter().enumerate() {
        let x = 10 + i as i32 * 20;
        hero::tiny(fb, x + 8, 20, *p, 1, t, 3);
        hero::tiny(fb, x + 8, 44, *p, -1, t, 3);
        hero::tiny(fb, x + 8, 68, *p, 1, t, (i % 4) as u8);
    }
    for (i, l) in ["rust", "moss", "slate", "ember", "ash", "void"]
        .iter()
        .enumerate()
    {
        let look = tiles::look(l);
        let ctx = Ctx {
            look: &look,
            t,
            exit_open: i % 2 == 0,
            trans: if i % 2 == 0 {
                TransState::Active(5)
            } else {
                TransState::Dormant
            },
            ring: if i == 0 { 20 } else { 0 },
        };
        let tiles_row = b".W#o*Xqdfst=B1";
        for (k, &c) in tiles_row.iter().enumerate() {
            let x = 4 + k as i32 * 18;
            let y = 80 + i as i32 * 18;
            let mut cell = kind_of(c);
            if c == b'q' && i == 1 {
                cell.f |= game::sim::SLEEP;
            }
            tiles::thing(fb, cell, x, y, k as i32, i as i32, &ctx);
        }
        let mut b = kind_of(b' ');
        b.k = game::sim::K::Boom;
        b.d = (i % 4) as u8;
        b.x = if i % 2 == 0 {
            game::sim::K::Bit
        } else {
            game::sim::K::Empty
        };
        tiles::thing(fb, b, 4 + 14 * 18, 80 + i as i32 * 18, 0, 0, &ctx);
    }
}

/// Play every chamber's recorded solution on every difficulty through the
/// real play layer, drawing every frame, then run the menus with scripted
/// keys and render the songs.
fn selftest(verbose: bool) -> bool {
    use config::Difficulty;
    use game::common::{Out, Stats};
    use game::play::{Outcome, Play};
    let mut ok = true;
    let mut fb = fb::Fb::new();
    for n in 0..game::LEVELS {
        for d in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
            let c = game::chamber::builtin(n);
            let cmds = game::chamber::solution(n, d);
            let mut p = Play::new(c, d, n + 1).with_script(cmds.clone());
            let mut st = Stats::new(5);
            let t0 = Instant::now();
            let mut worst = Duration::ZERO;
            let mut frames = 0u32;
            let mut outcome = Outcome::Playing;
            let limit = cmds.len() as u32 * 6 + 400;
            while frames < limit && outcome == Outcome::Playing {
                let f0 = Instant::now();
                let mut out = Out::default();
                outcome = p.update(&input::Input::default(), &mut st, &mut out);
                p.draw(&mut fb, &st, 0);
                worst = worst.max(f0.elapsed());
                frames += 1;
            }
            let per = t0.elapsed().as_secs_f64() * 1000.0 / frames.max(1) as f64;
            if verbose {
                println!(
                    "chamber {:>2} {:<6} {:>6} frames  {:?}  score {:>6}  {:.3} ms/frame (worst {:.2} ms)",
                    n + 1,
                    d.name(),
                    frames,
                    outcome,
                    st.score,
                    per,
                    worst.as_secs_f64() * 1000.0
                );
            }
            if outcome != Outcome::Cleared {
                println!("  chamber {} {} was not cleared", n + 1, d.name());
                ok = false;
            }
            if per > 4.0 && !cfg!(debug_assertions) {
                println!("  too slow");
                ok = false;
            }
        }
    }
    // The menus: title, options, a game, pause, the editor, quit.
    let mut g = game::Game::new(config::Config::default(), config::Save::default(), false);
    let script: &[(u32, input::Key)] = &[
        (20, input::Key::Down),
        (24, input::Key::Down),
        (28, input::Key::Down),
        (32, input::Key::Down),
        (36, input::Key::Down),
        (40, input::Key::Down),
        (45, input::Key::Fire),
        (60, input::Key::Back),
        (80, input::Key::Up),
        (85, input::Key::Up),
        (90, input::Key::Up),
        (95, input::Key::Up),
        (100, input::Key::Up),
        (105, input::Key::Up),
        (110, input::Key::Fire),
        (140, input::Key::Fire),
        (170, input::Key::Back),
        (230, input::Key::Fire),
        (400, input::Key::Back),
        (420, input::Key::Down),
        (425, input::Key::Down),
        (430, input::Key::Fire),
        (445, input::Key::Fire),
        (460, input::Key::Down),
        (465, input::Key::Fire),
        (480, input::Key::Down),
        (485, input::Key::Down),
        (490, input::Key::Down),
        (495, input::Key::Fire),
        (520, input::Key::Back),
    ];
    let mut ctl = input::Controls::keyboard_only();
    let mut seen = std::collections::HashSet::new();
    for f in 0..600u32 {
        for (at, k) in script {
            if *at == f {
                ctl.key(*k, true);
            }
            if *at + 2 == f {
                ctl.key(*k, false);
            }
        }
        let inp = ctl.frame();
        g.update(inp);
        g.draw(&mut fb);
        let _ = g.take_cmds();
        seen.insert(format!("{:?}", g.scr));
    }
    if verbose {
        let mut v: Vec<_> = seen.iter().cloned().collect();
        v.sort();
        println!("screens visited: {}", v.join(" "));
    }
    for s in [
        "Controls", "Options", "Story", "Brief", "Play", "Pause", "Title", "Editor",
    ] {
        if !seen.contains(s) {
            println!("menu script never reached {s}");
            ok = false;
        }
    }
    for &id in songs::ALL {
        let mut eng = audio::Engine::new();
        eng.handle(audio::Cmd::Music(Some(id)));
        let mut buf = vec![0f32; 44100 * 2];
        let mut peak = 0f32;
        for _ in 0..5 {
            eng.render(&mut buf);
            peak = buf.iter().fold(peak, |p, x| p.max(x.abs()));
        }
        if verbose {
            println!("song {:<9} peak {:.2}", id.name(), peak);
        }
        if !(0.05..0.97).contains(&peak) {
            ok = false;
        }
    }
    println!("{}", if ok { "selftest OK" } else { "selftest FAILED" });
    ok
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_screen_snaps_to_a_real_picture() {
        let dir = std::env::temp_dir().join(format!("nirux-iii-snap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for s in super::SNAP_SCREENS {
            let g = super::snap_game(s, 150).unwrap_or_else(|e| panic!("{s}: {e}"));
            let mut fb = crate::fb::Fb::new();
            g.draw(&mut fb);
            let colours: std::collections::HashSet<u8> = fb.px.iter().copied().collect();
            assert!(colours.len() >= 5, "{s}: only {} colours", colours.len());
            let f = dir.join(format!("{s}.ppm"));
            super::snap(s, 2, f.to_str().unwrap()).unwrap();
            assert!(std::fs::metadata(&f).unwrap().len() > 300_000, "{s}");
        }
        assert!(super::snap_game("nonsense", 1).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_selftest_passes() {
        assert!(super::selftest(false));
    }
}
