//! The game: the title screen and menus, the prologue, the briefings,
//! playing a chamber, pause, chamber clear, game over, high score entry,
//! the chamber select, your own chambers, the editor, the ending and the
//! attract mode, as one state machine stepped 60 times a second.
pub mod chamber;
pub mod common;
pub mod editor;
pub mod play;
pub mod screens;
pub mod sim;
pub mod solver;
pub mod tiles;

use crate::audio::Cmd;
use crate::config::{Config, Difficulty, Save, Score};
use crate::fb::Fb;
use crate::input::Input;
use crate::palette::*;
use crate::sfx::Sfx;
use crate::songs::SongId;
use chamber::Chamber;
use common::{Out, Stats};
use play::{Outcome, Play};

/// The ten chambers of Deep Storage.
pub const LEVELS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scr {
    Title,
    /// The prologue: what became of ECHO after NIRUX II.
    Story,
    /// Before a chamber: ECHO's briefing.
    Brief,
    Play,
    Pause,
    Clear,
    Over,
    Entry,
    Scores,
    /// The chamber select.
    Select,
    /// The chambers made in the editor.
    Custom,
    Editor,
    Victory,
    Controls,
    Options,
    Demo,
}

/// What is being played.
#[derive(Clone, Debug, PartialEq)]
pub enum Run {
    /// The ten chambers, from `Game::lvl` on.
    Main,
    /// One of your chambers, from the list.
    Custom(Box<Chamber>),
    /// A chamber tried out from the editor.
    Test(Box<Chamber>),
}

/// The pointer, in picture pixels, for the editor.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mouse {
    pub x: i32,
    pub y: i32,
    pub on: bool,
    /// Buttons held: left, middle, right.
    pub held: [bool; 3],
    pub pressed: [bool; 3],
    /// Wheel steps this frame (up is negative).
    pub wheel: i32,
    pub moved: bool,
}

/// The song for a chamber's music name.
pub fn chamber_song(name: &str) -> SongId {
    match name {
        "fall" => SongId::Fall,
        "echoes" => SongId::Echoes,
        "bells" => SongId::Bells,
        "dark" => SongId::Dark,
        "static" => SongId::Static,
        _ => SongId::Dig,
    }
}

/// The border colour for a chamber's look.
pub fn look_border(look: &str) -> u8 {
    match look {
        "moss" => GREEN,
        "slate" => BLUE,
        "ember" => RED,
        "ash" => DGREY,
        "void" => PURPLE,
        _ => BROWN,
    }
}

pub struct Game {
    pub scr: Scr,
    pub t: u32,
    pub sel: usize,
    pub cfg: Config,
    pub save: Save,
    pub play: Option<Play>,
    /// The built-in chamber being played (0 to 9).
    pub lvl: usize,
    pub run: Run,
    pub stats: Stats,
    pub diff: Difficulty,
    pub cmds: Vec<Cmd>,
    pub quit: bool,
    pub fullscreen_req: Option<bool>,
    pub cfg_dirty: bool,
    pub idle: u32,
    pub entry: [u8; 3],
    pub entry_pos: usize,
    /// The clear bonuses: bits, time, the shard, no scarf lost.
    pub tally: [u32; 4],
    pub tally_shown: u32,
    pub demo_left: u32,
    pub frames: u64,
    pub persist: bool,
    pub last_place: Option<usize>,
    pub controls_back: Scr,
    pub pad: crate::pad::Status,
    pub page: usize,
    pub page_t: u32,
    pub story_attract: bool,
    /// NIRUX II (or the first game) has been beaten here: welcome back.
    pub veteran: bool,
    pub editor: Option<editor::Editor>,
    pub custom: Vec<(std::path::PathBuf, Result<Chamber, String>)>,
    /// Key symbols pressed this frame, for typing in the editor.
    pub keys: Vec<u32>,
    pub mouse: Mouse,
    /// The editor is taking typed text: letter keys are not controls.
    pub typing: bool,
}

impl Game {
    pub fn new(cfg: Config, save: Save, persist: bool) -> Game {
        let diff = cfg.difficulty;
        let mut g = Game {
            scr: Scr::Title,
            t: 0,
            sel: 0,
            cfg,
            save,
            play: None,
            lvl: 0,
            run: Run::Main,
            stats: Stats::new(5),
            diff,
            cmds: Vec::new(),
            quit: false,
            fullscreen_req: None,
            cfg_dirty: false,
            idle: 0,
            entry: [b'A'; 3],
            entry_pos: 0,
            tally: [0; 4],
            tally_shown: 0,
            demo_left: 0,
            frames: 0,
            persist,
            last_place: None,
            controls_back: Scr::Title,
            pad: crate::pad::Status::None,
            page: 0,
            page_t: 0,
            story_attract: false,
            veteran: false,
            editor: None,
            custom: Vec::new(),
            keys: Vec::new(),
            mouse: Mouse::default(),
            typing: false,
        };
        g.go(Scr::Title);
        g
    }

    fn music(&mut self, s: Option<SongId>) {
        self.cmds.push(Cmd::Music(s));
    }

    fn sfx(&mut self, s: Sfx) {
        self.cmds.push(Cmd::Sfx(s));
    }

    /// The chamber of the current run.
    pub fn chamber(&self) -> Chamber {
        match &self.run {
            Run::Main => chamber::builtin(self.lvl),
            Run::Custom(c) | Run::Test(c) => (**c).clone(),
        }
    }

    /// The chamber's number on screen (0 for your own).
    pub fn chamber_no(&self) -> usize {
        match self.run {
            Run::Main => self.lvl + 1,
            _ => 0,
        }
    }

    pub fn go(&mut self, s: Scr) {
        self.scr = s;
        self.t = 0;
        self.typing = false;
        match s {
            Scr::Title => {
                self.music(Some(SongId::Title));
                self.sel = 0;
                self.idle = 0;
                self.play = None;
            }
            Scr::Select | Scr::Options => self.sel = 0,
            Scr::Custom => {
                self.custom = chamber::user_chambers();
                self.sel = self.sel.min(self.custom.len());
                self.music(Some(SongId::Title));
            }
            Scr::Brief => {
                let song = chamber_song(&self.chamber().music);
                self.music(Some(song));
            }
            Scr::Clear => self.music(Some(SongId::Shard)),
            Scr::Over => self.music(Some(SongId::GameOver)),
            Scr::Victory => self.music(Some(SongId::Ending)),
            Scr::Story => {
                self.music(Some(SongId::Legend));
                self.page = 0;
                self.page_t = 0;
            }
            Scr::Editor => self.music(Some(SongId::Editor)),
            _ => {}
        }
    }

    pub fn start_run(&mut self, lvl: usize) {
        self.diff = self.cfg.difficulty;
        self.stats = Stats::new(self.diff.lives() + self.veteran as i32);
        self.lvl = lvl;
        self.run = Run::Main;
        self.go(Scr::Brief);
    }

    fn start_custom(&mut self, c: Chamber, test: bool) {
        self.diff = self.cfg.difficulty;
        self.stats = Stats::new(self.diff.lives());
        self.run = if test {
            Run::Test(Box::new(c))
        } else {
            Run::Custom(Box::new(c))
        };
        if test {
            self.start_chamber();
        } else {
            self.go(Scr::Brief);
        }
    }

    pub fn start_chamber(&mut self) {
        let c = self.chamber();
        if self.scr != Scr::Brief {
            let song = chamber_song(&c.music);
            self.music(Some(song));
        }
        self.play = Some(Play::new(c, self.diff, self.chamber_no()));
        self.stats.deaths_this_level = 0;
        self.go(Scr::Play);
    }

    /// The attract mode: a recorded solution of one of the first chambers.
    fn start_demo(&mut self) {
        let n = (self.frames / 7 % 3) as usize;
        self.lvl = n;
        self.run = Run::Main;
        self.diff = Difficulty::Normal;
        self.stats = Stats::new(5);
        let cmds = chamber::solution(n, Difficulty::Normal);
        self.play =
            Some(Play::new(chamber::builtin(n), Difficulty::Normal, n + 1).with_script(cmds));
        let song = chamber_song(&chamber::builtin(n).music);
        self.music(Some(song));
        self.demo_left = 60 * 40;
        self.scr = Scr::Demo;
        self.t = 0;
    }

    pub fn start_attract_demo(&mut self) {
        self.start_demo();
    }

    pub fn hi(&self) -> u32 {
        self.save.scores.first().map(|s| s.score).unwrap_or(0)
    }

    /// The border colour this frame.
    pub fn border(&self) -> u8 {
        match self.scr {
            Scr::Play | Scr::Demo | Scr::Pause | Scr::Brief | Scr::Clear => {
                look_border(&self.chamber().look)
            }
            Scr::Over => RED,
            Scr::Victory | Scr::Entry => GREEN,
            Scr::Story => BLACK,
            Scr::Editor => DGREY,
            _ => BLUE,
        }
    }

    fn apply_out(&mut self, out: Out) {
        for s in out.sfx {
            self.cmds.push(Cmd::Sfx(s));
        }
        if let Some(m) = out.music {
            self.cmds.push(Cmd::Music(Some(m)));
        }
    }

    fn menu_nav(&mut self, inp: &Input, n: usize) {
        if inp.p_up {
            self.sel = (self.sel + n - 1) % n;
            self.sfx(Sfx::MenuMove);
        }
        if inp.p_down {
            self.sel = (self.sel + 1) % n;
            self.sfx(Sfx::MenuMove);
        }
    }

    pub const TITLE_ITEMS: usize = 9;

    pub fn update(&mut self, inp: Input) {
        self.t = self.t.wrapping_add(1);
        self.frames += 1;
        let ok = inp.p_fire || inp.p_start || inp.p_jump;
        match self.scr {
            Scr::Title => {
                if inp.any_pressed() || inp.p_up || inp.p_down || inp.p_left || inp.p_right {
                    self.idle = 0;
                } else {
                    self.idle += 1;
                }
                self.menu_nav(&inp, Self::TITLE_ITEMS);
                if self.sel == 4 && (inp.p_left || inp.p_right) {
                    self.cfg.difficulty = if inp.p_left {
                        self.cfg.difficulty.prev()
                    } else {
                        self.cfg.difficulty.next()
                    };
                    self.cfg_dirty = true;
                    self.sfx(Sfx::MenuMove);
                }
                if ok {
                    self.sfx(Sfx::MenuSelect);
                    match self.sel {
                        0 => {
                            self.start_run(0);
                            self.story_attract = false;
                            self.go(Scr::Story);
                        }
                        1 => self.go(Scr::Select),
                        2 => {
                            self.sel = 0;
                            self.go(Scr::Custom);
                        }
                        3 => {
                            self.editor = Some(editor::Editor::new());
                            self.go(Scr::Editor);
                        }
                        4 => {
                            self.cfg.difficulty = self.cfg.difficulty.next();
                            self.cfg_dirty = true;
                        }
                        5 => {
                            self.controls_back = Scr::Title;
                            self.go(Scr::Controls);
                        }
                        6 => self.go(Scr::Options),
                        7 => self.go(Scr::Scores),
                        _ => self.quit = true,
                    }
                } else if inp.p_back {
                    self.sel = Self::TITLE_ITEMS - 1;
                }
                if self.idle > 60 * 22 {
                    self.story_attract = true;
                    self.go(Scr::Story);
                    self.idle = 1;
                }
            }
            Scr::Select => {
                self.menu_nav(&inp, LEVELS + 1);
                let reached = self.save.best_reached() as usize;
                if ok {
                    if self.sel == LEVELS {
                        self.go(Scr::Title);
                        self.sel = 1;
                    } else if self.sel < reached {
                        self.sfx(Sfx::MenuSelect);
                        self.start_run(self.sel);
                    } else {
                        self.sfx(Sfx::Clang);
                    }
                } else if inp.p_back {
                    self.go(Scr::Title);
                    self.sel = 1;
                }
            }
            Scr::Custom => {
                let n = self.custom.len() + 1;
                self.menu_nav(&inp, n);
                if ok {
                    if self.sel >= self.custom.len() {
                        self.go(Scr::Title);
                        self.sel = 2;
                    } else if let Ok(c) = self.custom[self.sel].1.clone() {
                        if c.validate().is_empty() {
                            self.sfx(Sfx::MenuSelect);
                            self.start_custom(c, false);
                        } else {
                            self.sfx(Sfx::Clang);
                        }
                    } else {
                        self.sfx(Sfx::Clang);
                    }
                } else if inp.p_special && self.sel < self.custom.len() {
                    // Open it in the editor.
                    if let Ok(c) = self.custom[self.sel].1.clone() {
                        let mut e = editor::Editor::new();
                        e.open(c, Some(self.custom[self.sel].0.clone()));
                        self.editor = Some(e);
                        self.go(Scr::Editor);
                    }
                } else if inp.p_back {
                    self.go(Scr::Title);
                    self.sel = 2;
                }
            }
            Scr::Editor => {
                let Some(mut e) = self.editor.take() else {
                    self.go(Scr::Title);
                    return;
                };
                let act = e.update(&inp, &self.keys, &self.mouse, &mut self.cmds);
                self.typing = e.typing();
                self.editor = Some(e);
                match act {
                    editor::Action::Stay => {}
                    editor::Action::Leave => {
                        self.go(Scr::Title);
                        self.sel = 3;
                    }
                    editor::Action::Test(c) => self.start_custom(*c, true),
                }
            }
            Scr::Options => {
                self.menu_nav(&inp, 6);
                let dir = if inp.p_left {
                    -1
                } else if inp.p_right || ok {
                    1
                } else {
                    0
                };
                if dir != 0 {
                    let c = &mut self.cfg;
                    match self.sel {
                        0 => c.crt = !c.crt,
                        1 => {
                            c.fullscreen = !c.fullscreen;
                            self.fullscreen_req = Some(c.fullscreen);
                        }
                        2 => c.music = (c.music as i32 + dir).clamp(0, 10) as u8,
                        3 => c.sfx = (c.sfx as i32 + dir).clamp(0, 10) as u8,
                        4 => c.echo = !c.echo,
                        _ => {}
                    }
                    if self.sel == 5 && ok {
                        self.go(Scr::Title);
                        self.sel = 6;
                    } else if self.sel < 5 {
                        self.cfg_dirty = true;
                        let (m, s, e) = (self.cfg.music, self.cfg.sfx, self.cfg.echo);
                        self.cmds.push(Cmd::Volume {
                            music: m as f32 / 10.0,
                            sfx: s as f32 / 10.0,
                        });
                        self.cmds.push(Cmd::Echo(e));
                        self.sfx(Sfx::MenuMove);
                    }
                }
                if inp.p_back {
                    self.go(Scr::Title);
                    self.sel = 6;
                }
            }
            Scr::Scores => {
                if ok || inp.p_back {
                    self.go(Scr::Title);
                } else if self.idle > 0 && self.t > 60 * 9 {
                    self.start_demo();
                }
            }
            Scr::Story => {
                self.page_t += 1;
                let full = screens::story_page_len(self.page) as u32 * 2 + 30;
                let attract_key = self.story_attract
                    && (inp.any_pressed() || inp.p_up || inp.p_down || inp.p_left || inp.p_right);
                if attract_key {
                    self.go(Scr::Title);
                } else if inp.p_back {
                    self.end_story();
                } else if ok && self.page_t < full {
                    self.page_t = full;
                } else if (ok && self.page_t > 12) || self.page_t > full + 300 {
                    self.page += 1;
                    self.page_t = 0;
                    self.sfx(if self.page == 2 {
                        Sfx::Bell
                    } else {
                        Sfx::MenuMove
                    });
                    if self.page >= screens::STORY_PAGES {
                        self.end_story();
                    }
                }
            }
            Scr::Brief => {
                if inp.p_back {
                    match self.run {
                        Run::Main => self.go(Scr::Title),
                        _ => self.go(Scr::Custom),
                    }
                } else if self.t > 40 && ok {
                    self.start_chamber();
                }
            }
            Scr::Play => {
                if inp.p_back || inp.p_start {
                    self.scr = Scr::Pause;
                    self.sel = 0;
                    self.sfx(Sfx::MenuMove);
                    return;
                }
                let mut out = Out::default();
                let outcome = match self.play.as_mut() {
                    Some(p) => p.update(&inp, &mut self.stats, &mut out),
                    None => Outcome::Lost,
                };
                self.apply_out(out);
                match outcome {
                    Outcome::Playing => {}
                    Outcome::Cleared => self.cleared(),
                    Outcome::Lost => self.lost(),
                }
            }
            Scr::Demo => {
                if inp.any_pressed() || inp.p_up || inp.p_down || inp.p_left || inp.p_right {
                    self.go(Scr::Title);
                    return;
                }
                let mut out = Out::default();
                let mut outcome = Outcome::Playing;
                if let Some(p) = self.play.as_mut() {
                    outcome = p.update(&Input::default(), &mut self.stats, &mut out);
                }
                self.apply_out(out);
                self.demo_left = self.demo_left.saturating_sub(1);
                if self.demo_left == 0 || outcome != Outcome::Playing {
                    self.go(Scr::Title);
                }
            }
            Scr::Pause => {
                self.menu_nav(&inp, 4);
                if inp.p_back {
                    self.scr = Scr::Play;
                } else if ok {
                    match self.sel {
                        0 => self.scr = Scr::Play,
                        1 => {
                            // Starting the chamber again costs a piece of
                            // the scarf.
                            self.sfx(Sfx::PlayerDie);
                            self.lost();
                        }
                        2 => {
                            self.controls_back = Scr::Pause;
                            self.scr = Scr::Controls;
                            self.t = 0;
                        }
                        _ => match self.run {
                            Run::Test(_) => self.back_to_editor(),
                            Run::Custom(_) => self.go(Scr::Custom),
                            Run::Main => self.go(Scr::Title),
                        },
                    }
                }
            }
            Scr::Controls => {
                if (ok || inp.p_back) && self.t > 10 {
                    self.sfx(Sfx::MenuSelect);
                    if self.controls_back == Scr::Pause {
                        self.scr = Scr::Pause;
                        self.sel = 2;
                    } else {
                        self.go(Scr::Title);
                        self.sel = 5;
                    }
                }
            }
            Scr::Clear => {
                let total: u32 = self.tally.iter().sum();
                if self.t > 60 && self.tally_shown < total {
                    let step = (total / 60).max(100);
                    self.tally_shown = (self.tally_shown + step).min(total);
                    if self.t % 3 == 0 {
                        self.sfx(Sfx::Tally);
                    }
                }
                if self.t > 150 && ok {
                    match self.run {
                        Run::Main => {
                            if self.lvl + 1 < LEVELS {
                                self.lvl += 1;
                                self.go(Scr::Brief);
                            } else {
                                self.go(Scr::Victory);
                            }
                        }
                        Run::Custom(_) => self.go(Scr::Custom),
                        Run::Test(_) => self.back_to_editor(),
                    }
                }
            }
            Scr::Over => {
                if self.t > 420 || (self.t > 90 && ok) {
                    match self.run {
                        Run::Main => self.after_run(),
                        Run::Custom(_) => self.go(Scr::Custom),
                        Run::Test(_) => self.back_to_editor(),
                    }
                }
            }
            Scr::Victory => {
                let end = 900 + screens::credits_stop() as u32 * 2 + 600;
                if (self.t > 240 && ok) || self.t > end {
                    self.after_run();
                }
            }
            Scr::Entry => {
                let e = &mut self.entry[self.entry_pos.min(2)];
                const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .";
                let i = SET.iter().position(|c| c == e).unwrap_or(0);
                if inp.p_up {
                    *e = SET[(i + 1) % SET.len()];
                    self.cmds.push(Cmd::Sfx(Sfx::MenuMove));
                }
                if inp.p_down {
                    *e = SET[(i + SET.len() - 1) % SET.len()];
                    self.cmds.push(Cmd::Sfx(Sfx::MenuMove));
                }
                if inp.p_left && self.entry_pos > 0 {
                    self.entry_pos -= 1;
                }
                if inp.p_right && self.entry_pos < 2 {
                    self.entry_pos += 1;
                }
                if ok || inp.p_start {
                    self.sfx(Sfx::MenuSelect);
                    if self.entry_pos < 2 && !inp.p_start {
                        self.entry_pos += 1;
                    } else {
                        let name: String = self.entry.iter().map(|&c| c as char).collect();
                        let place = self.save.insert(Score {
                            name,
                            score: self.stats.score,
                            sector: self.lvl as u8 + 1,
                            difficulty: self.diff,
                        });
                        self.last_place = Some(place);
                        if self.persist {
                            self.save.save();
                        }
                        self.go(Scr::Scores);
                    }
                }
            }
        }
    }

    fn back_to_editor(&mut self) {
        self.play = None;
        self.go(Scr::Editor);
    }

    /// The shard is taken: count the bonuses and remember the progress.
    fn cleared(&mut self) {
        let Some(p) = self.play.as_ref() else {
            return;
        };
        let n = self.chamber_no().max(1) as u32;
        let secs = p.seconds_left();
        let time = secs * play::SECOND_PTS;
        let shard = 1000 * n;
        let clean = if self.stats.deaths_this_level == 0 {
            500 * n
        } else {
            0
        };
        self.tally = [p.sim.got, time, shard, clean];
        self.tally_shown = 0;
        if self.stats.add(time + shard + clean) {
            self.sfx(Sfx::ExtraLife);
        }
        if self.run == Run::Main {
            self.stats.shards = self.stats.shards.max(self.lvl as u32 + 1);
            let next = (self.lvl + 2).min(LEVELS) as u8;
            self.save.reach(self.diff, next);
            if self.lvl + 1 >= LEVELS {
                self.save.cleared = true;
            }
            if self.persist {
                self.save.save();
            }
        }
        self.go(Scr::Clear);
    }

    /// NIRUX was lost: a piece of the scarf burns, and the chamber starts
    /// again, or the game is over.
    fn lost(&mut self) {
        self.stats.lives -= 1;
        self.stats.deaths_this_level += 1;
        if self.stats.lives <= 0 {
            self.go(Scr::Over);
        } else {
            let deaths = self.stats.deaths_this_level;
            let c = self.chamber();
            self.play = Some(Play::new(c, self.diff, self.chamber_no()));
            self.stats.deaths_this_level = deaths;
            self.scr = Scr::Play;
            self.t = 0;
        }
    }

    fn end_story(&mut self) {
        if self.story_attract {
            self.story_attract = false;
            self.go(Scr::Scores);
        } else {
            self.go(Scr::Brief);
        }
    }

    fn after_run(&mut self) {
        if self.run == Run::Main && self.save.qualifies(self.stats.score) {
            self.entry_pos = 0;
            self.go(Scr::Entry);
            self.music(Some(SongId::Title));
        } else {
            self.go(Scr::Title);
        }
    }

    pub fn draw(&self, fb: &mut Fb) {
        screens::draw(self, fb);
    }

    pub fn take_cmds(&mut self) -> Vec<Cmd> {
        std::mem::take(&mut self.cmds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(g: &mut Game, f: impl Fn(&mut Input)) {
        let mut i = Input::default();
        f(&mut i);
        g.update(i);
    }

    #[test]
    fn the_prologue_plays_before_chamber_one_and_in_the_attract_loop() {
        let mut g = Game::new(Config::default(), Save::default(), false);
        for _ in 0..60 * 23 {
            g.update(Input::default());
        }
        assert_eq!(g.scr, Scr::Story);
        assert!(g.story_attract);
        for _ in 0..60 * 120 {
            g.update(Input::default());
            if g.scr != Scr::Story {
                break;
            }
        }
        assert_eq!(g.scr, Scr::Scores);
        for _ in 0..60 * 10 {
            g.update(Input::default());
        }
        assert_eq!(g.scr, Scr::Demo, "then a recorded chamber plays");
        g.go(Scr::Title);
        press(&mut g, |i| i.p_fire = true);
        assert_eq!(g.scr, Scr::Story);
        press(&mut g, |i| i.p_back = true);
        assert_eq!((g.scr, g.lvl), (Scr::Brief, 0));
    }

    #[test]
    fn a_lost_life_burns_the_scarf_and_restarting_costs_one() {
        let mut g = Game::new(Config::default(), Save::default(), false);
        g.start_run(0);
        g.start_chamber();
        let lives = g.stats.lives;
        // Pause, then restart the chamber.
        press(&mut g, |i| i.p_back = true);
        assert_eq!(g.scr, Scr::Pause);
        press(&mut g, |i| i.p_down = true);
        press(&mut g, |i| i.p_fire = true);
        assert_eq!(g.scr, Scr::Play);
        assert_eq!(g.stats.lives, lives - 1);
        g.stats.lives = 1;
        g.lost();
        assert_eq!(g.scr, Scr::Over);
    }

    #[test]
    fn clearing_a_chamber_opens_the_next_in_the_select() {
        let mut g = Game::new(Config::default(), Save::default(), false);
        g.start_run(0);
        g.start_chamber();
        let cmds = chamber::solution(0, g.diff);
        for k in 0..60 * 120 {
            if g.scr != Scr::Play {
                break;
            }
            // Feed the recording one command a tick, as held keys.
            let c = cmds.get(k / 6).copied().unwrap_or(sim::Cmd::NONE);
            let mut i = Input::default();
            match c.dir {
                Some(0) => i.up = true,
                Some(1) => i.right = true,
                Some(2) => i.down = true,
                Some(3) => i.left = true,
                _ => {}
            }
            i.fire = c.grab;
            g.update(i);
        }
        assert_eq!(g.scr, Scr::Clear);
        assert_eq!(g.save.best_reached(), 2);
        assert!(g.stats.score > 0);
    }
}
