//! Chambers as text: a header of `key: value` lines, then `map:` and one
//! character per tile. The built-in chambers in `assets/chambers/` are
//! embedded in the program; the editor writes the same format to
//! `~/.local/share/nirux-iii/chambers/`. See the README for the format.
use crate::config::Difficulty;

/// The tiles, by their character in a chamber file.
pub const TILES: &[(u8, &str)] = &[
    (b' ', "EMPTY"),
    (b'.', "DIRT"),
    (b'W', "BEDROCK"),
    (b'#', "MEMORY WALL"),
    (b'o', "DEAD BLOCK"),
    (b'*', "BIT"),
    (b'P', "NIRUX START"),
    (b'X', "EXIT"),
    (b'q', "ORPHAN"),
    (b'd', "DAEMON"),
    (b'f', "FORK"),
    (b'Q', "ORPHAN, CRON"),
    (b'D', "DAEMON, CRON"),
    (b's', "THE STATIC"),
    (b't', "TRANSCODER"),
    (b'=', "GATE, SHUT"),
    (b'_', "GATE, OPEN"),
    (b'B', "CRON BELL"),
    (b'1', "PIPE 1"),
    (b'2', "PIPE 2"),
    (b'3', "PIPE 3"),
    (b'4', "PIPE 4"),
    (b'5', "PIPE 5"),
    (b'6', "PIPE 6"),
    (b'7', "PIPE 7"),
    (b'8', "PIPE 8"),
    (b'9', "PIPE 9"),
];

pub fn tile_name(c: u8) -> &'static str {
    TILES.iter().find(|t| t.0 == c).map(|t| t.1).unwrap_or("?")
}

/// The chamber songs, by the name used in the files.
pub const MUSIC: &[&str] = &["dig", "fall", "echoes", "bells", "dark", "static"];
/// The colour sets for dirt and walls.
pub const LOOKS: &[&str] = &["rust", "moss", "slate", "ember", "ash", "void"];

pub const MIN_W: usize = 12;
pub const MIN_H: usize = 8;
pub const MAX_W: usize = 100;
pub const MAX_H: usize = 60;
/// The longest line ECHO, the Static or the Reaper may say (it must fit the
/// briefing screen next to the speaker's name).
pub const LINE_MAX: usize = 32;
pub const NAME_MAX: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chamber {
    pub name: String,
    /// The bits to collect on Easy, Normal and Hard.
    pub quota: [u32; 3],
    /// Seconds on Easy, Normal and Hard.
    pub time: [u32; 3],
    pub music: String,
    pub look: String,
    pub echo: Vec<String>,
    pub static_says: Vec<String>,
    pub reaper: Vec<String>,
    /// A line of advice under the briefing.
    pub tip: Vec<String>,
    /// Only the visor's light shows the chamber.
    pub dark: bool,
    /// What the cron bells do: any of swap, gravity, wake.
    pub bells: Vec<String>,
    /// Seconds between bells.
    pub bell_every: u32,
    /// Seconds gravity stays reversed after a bell.
    pub gravity_time: u32,
    /// The Static turns to dead blocks when it reaches this many tiles.
    pub static_max: u32,
    /// Seconds before the Static grows fast.
    pub static_fast: u32,
    /// Seconds a transcoder wall works once woken.
    pub transcode: u32,
    /// Seconds between forks splitting, and how many there may be.
    pub fork_every: u32,
    pub fork_max: u32,
    pub w: usize,
    pub h: usize,
    pub map: Vec<u8>,
}

impl Default for Chamber {
    fn default() -> Self {
        Chamber {
            name: "NEW CHAMBER".into(),
            quota: [8, 10, 12],
            time: [180, 150, 120],
            music: "dig".into(),
            look: "rust".into(),
            echo: Vec::new(),
            static_says: Vec::new(),
            reaper: Vec::new(),
            tip: Vec::new(),
            dark: false,
            bells: Vec::new(),
            bell_every: 20,
            gravity_time: 3,
            static_max: 120,
            static_fast: 40,
            transcode: 25,
            fork_every: 6,
            fork_max: 12,
            w: 0,
            h: 0,
            map: Vec::new(),
        }
    }
}

/// One to three numbers: one is Normal (Easy and Hard follow from it).
fn triple(v: &str, easy: f32, hard: f32) -> Option<[u32; 3]> {
    let n: Vec<u32> = v
        .split(|c: char| c.is_whitespace() || c == '/' || c == ',')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().ok())
        .collect::<Option<_>>()?;
    match n.len() {
        1 => Some([
            ((n[0] as f32 * easy).round() as u32).max(1),
            n[0],
            ((n[0] as f32 * hard).round() as u32).max(1),
        ]),
        3 => Some([n[0], n[1], n[2]]),
        _ => None,
    }
}

impl Chamber {
    /// A new chamber: bedrock round the edge, dirt inside, NIRUX at the
    /// upper left and the exit at the lower right.
    pub fn blank(w: usize, h: usize) -> Chamber {
        let (w, h) = (w.clamp(MIN_W, MAX_W), h.clamp(MIN_H, MAX_H));
        let mut map = vec![b'.'; w * h];
        for y in 0..h {
            for x in 0..w {
                if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                    map[y * w + x] = b'W';
                }
            }
        }
        map[w + 1] = b'P';
        map[(h - 2) * w + w - 2] = b'X';
        Chamber {
            w,
            h,
            map,
            ..Chamber::default()
        }
    }

    pub fn at(&self, x: usize, y: usize) -> u8 {
        self.map[y * self.w + x]
    }

    pub fn quota(&self, d: Difficulty) -> u32 {
        self.quota[d.index()]
    }

    pub fn time(&self, d: Difficulty) -> u32 {
        self.time[d.index()]
    }

    pub fn parse(text: &str) -> Result<Chamber, String> {
        let mut c = Chamber::default();
        let mut lines = text.lines();
        let mut rows: Vec<&str> = Vec::new();
        let mut in_map = false;
        for (n, line) in lines.by_ref().enumerate() {
            let n = n + 1;
            if in_map {
                rows.push(line.trim_end_matches('\r'));
                continue;
            }
            let l = line.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let Some((k, v)) = l.split_once(':') else {
                return Err(format!("line {n}: expected KEY: VALUE"));
            };
            let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
            let num = |v: &str| {
                v.parse::<u32>()
                    .map_err(|_| format!("line {n}: {k} needs a number"))
            };
            match k.as_str() {
                "map" => in_map = true,
                "name" => c.name = v.to_ascii_uppercase(),
                "quota" => {
                    c.quota = triple(v, 0.8, 1.15)
                        .ok_or(format!("line {n}: quota needs 1 or 3 numbers"))?
                }
                "time" => {
                    c.time =
                        triple(v, 1.3, 0.8).ok_or(format!("line {n}: time needs 1 or 3 numbers"))?
                }
                "music" => c.music = v.to_ascii_lowercase(),
                "look" => c.look = v.to_ascii_lowercase(),
                "echo" => c.echo.push(v.to_ascii_uppercase()),
                "static" => c.static_says.push(v.to_ascii_uppercase()),
                "reaper" => c.reaper.push(v.to_ascii_uppercase()),
                "tip" => c.tip.push(v.to_ascii_uppercase()),
                "dark" => c.dark = matches!(v, "yes" | "true" | "on"),
                "bells" => {
                    c.bells = v
                        .split(|ch: char| ch.is_whitespace() || ch == ',')
                        .filter(|s| !s.is_empty() && *s != "none")
                        .map(|s| s.to_ascii_lowercase())
                        .collect()
                }
                "bell_every" => c.bell_every = num(v)?,
                "gravity_time" => c.gravity_time = num(v)?,
                "static_max" => c.static_max = num(v)?,
                "static_fast" => c.static_fast = num(v)?,
                "transcode" => c.transcode = num(v)?,
                "fork_every" => c.fork_every = num(v)?,
                "fork_max" => c.fork_max = num(v)?,
                // The size is written for people reading the file; the map
                // itself decides.
                "size" => {}
                _ => return Err(format!("line {n}: unknown key {k}")),
            }
        }
        while rows.last().is_some_and(|r| r.trim().is_empty()) {
            rows.pop();
        }
        if rows.is_empty() {
            return Err("no map: the tiles follow a line \"map:\"".into());
        }
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        c.w = w;
        c.h = rows.len();
        c.map = Vec::with_capacity(w * rows.len());
        for r in &rows {
            let mut b: Vec<u8> = r.bytes().collect();
            // Short rows are filled with empty space (editors trim them).
            b.resize(w, b' ');
            c.map.extend_from_slice(&b);
        }
        Ok(c)
    }

    pub fn to_text(&self) -> String {
        let mut t = String::from("# NIRUX III chamber\n");
        let tri = |a: [u32; 3]| format!("{} {} {}", a[0], a[1], a[2]);
        t += &format!("name: {}\n", self.name);
        t += &format!("size: {}x{}\n", self.w, self.h);
        t += &format!("quota: {}\n", tri(self.quota));
        t += &format!("time: {}\n", tri(self.time));
        t += &format!("music: {}\nlook: {}\n", self.music, self.look);
        for l in &self.echo {
            t += &format!("echo: {l}\n");
        }
        for l in &self.static_says {
            t += &format!("static: {l}\n");
        }
        for l in &self.reaper {
            t += &format!("reaper: {l}\n");
        }
        for l in &self.tip {
            t += &format!("tip: {l}\n");
        }
        t += &format!("dark: {}\n", if self.dark { "yes" } else { "no" });
        t += &format!(
            "bells: {}\n",
            if self.bells.is_empty() {
                "none".to_string()
            } else {
                self.bells.join(" ")
            }
        );
        t += &format!(
            "bell_every: {}\ngravity_time: {}\n",
            self.bell_every, self.gravity_time
        );
        t += &format!(
            "static_max: {}\nstatic_fast: {}\ntranscode: {}\n",
            self.static_max, self.static_fast, self.transcode
        );
        t += &format!(
            "fork_every: {}\nfork_max: {}\n",
            self.fork_every, self.fork_max
        );
        t += "map:\n";
        for y in 0..self.h {
            t += std::str::from_utf8(&self.map[y * self.w..(y + 1) * self.w]).unwrap_or("");
            t.push('\n');
        }
        t
    }

    /// The bits NIRUX could reach: bits, nine for every daemon, one for
    /// every fork, and with a transcoder one for every dead block, anywhere
    /// connected to the start through anything but bedrock. Whether the
    /// exit is reachable too.
    pub fn reachable(&self) -> (u32, bool) {
        let Some(start) = self.map.iter().position(|&c| c == b'P') else {
            return (0, false);
        };
        let mut seen = vec![false; self.map.len()];
        let mut stack = vec![start];
        seen[start] = true;
        let (mut bits, mut exit) = (0, false);
        let trans = self.map.contains(&b't');
        // Pipes connect their two ends.
        let pipe_pair = |i: usize| {
            let c = self.map[i];
            self.map
                .iter()
                .enumerate()
                .find(|(j, &d)| *j != i && d == c)
                .map(|(j, _)| j)
        };
        while let Some(i) = stack.pop() {
            match self.map[i] {
                b'*' => bits += 1,
                b'd' | b'D' => bits += 9,
                b'f' => bits += 1,
                b'o' if trans => bits += 1,
                b'X' => exit = true,
                _ => {}
            }
            let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
            let mut next = Vec::with_capacity(5);
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && (nx as usize) < self.w && (ny as usize) < self.h {
                    next.push(ny as usize * self.w + nx as usize);
                }
            }
            if self.map[i].is_ascii_digit() {
                if let Some(j) = pipe_pair(i) {
                    next.push(j);
                }
            }
            for j in next {
                if !seen[j] && !matches!(self.map[j], b'W' | b'B') {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        (bits, exit)
    }

    /// Everything wrong with the chamber; empty when it can be played.
    pub fn validate(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.name.trim().is_empty() {
            p.push("IT NEEDS A NAME".to_string());
        }
        if self.name.len() > NAME_MAX {
            p.push(format!("THE NAME IS LONGER THAN {NAME_MAX}"));
        }
        if !(MIN_W..=MAX_W).contains(&self.w) || !(MIN_H..=MAX_H).contains(&self.h) {
            p.push(format!(
                "SIZE {}X{}: FROM {MIN_W}X{MIN_H} TO {MAX_W}X{MAX_H}",
                self.w, self.h
            ));
        }
        if self.map.len() != self.w * self.h {
            p.push("THE MAP IS NOT RECTANGULAR".into());
            return p;
        }
        let count = |c: u8| self.map.iter().filter(|&&m| m == c).count();
        match count(b'P') {
            1 => {}
            0 => p.push("NO START (P)".into()),
            n => p.push(format!("{n} STARTS: ONE ONLY")),
        }
        match count(b'X') {
            1 => {}
            0 => p.push("NO EXIT (X)".into()),
            n => p.push(format!("{n} EXITS: ONE ONLY")),
        }
        if let Some(bad) = self.map.iter().find(|c| !TILES.iter().any(|t| t.0 == **c)) {
            p.push(format!("UNKNOWN TILE '{}'", *bad as char));
        }
        for d in b'1'..=b'9' {
            let n = count(d);
            if n != 0 && n != 2 {
                p.push(format!("PIPE {} HAS {n} ENDS: IT NEEDS 2", d as char));
            }
        }
        let edge_ok = (0..self.w).all(|x| self.at(x, 0) == b'W' && self.at(x, self.h - 1) == b'W')
            && (0..self.h).all(|y| self.at(0, y) == b'W' && self.at(self.w - 1, y) == b'W');
        if !edge_ok {
            p.push("THE EDGE MUST BE BEDROCK (W)".into());
        }
        let (bits, exit) = self.reachable();
        if count(b'P') == 1 && count(b'X') == 1 && !exit {
            p.push("THE EXIT CANNOT BE REACHED".into());
        }
        let has_static = count(b's') > 0;
        for (i, q) in self.quota.iter().enumerate() {
            if *q == 0 {
                p.push("THE QUOTA MUST BE 1 OR MORE".into());
                break;
            }
            if *q > bits && !has_static {
                p.push(format!(
                    "QUOTA {q} ({}) BUT ONLY {bits} BITS REACHABLE",
                    ["EASY", "NORMAL", "HARD"][i]
                ));
                break;
            }
        }
        if self.time.iter().any(|t| !(10..=999).contains(t)) {
            p.push("TIME: 10 TO 999 SECONDS".into());
        }
        if !MUSIC.contains(&self.music.as_str()) {
            p.push(format!("UNKNOWN MUSIC {}", self.music.to_ascii_uppercase()));
        }
        if !LOOKS.contains(&self.look.as_str()) {
            p.push(format!("UNKNOWN LOOK {}", self.look.to_ascii_uppercase()));
        }
        for b in &self.bells {
            if !["swap", "gravity", "wake"].contains(&b.as_str()) {
                p.push(format!("UNKNOWN BELL EFFECT {}", b.to_ascii_uppercase()));
            }
        }
        if !self.bells.is_empty() && !(5..=300).contains(&self.bell_every) {
            p.push("BELL EVERY: 5 TO 300 SECONDS".into());
        }
        for l in self
            .echo
            .iter()
            .chain(&self.static_says)
            .chain(&self.reaper)
        {
            if l.len() > LINE_MAX {
                p.push(format!("A LINE IS LONGER THAN {LINE_MAX}"));
                break;
            }
        }
        if self.echo.len() > 2 || self.static_says.len() > 2 || self.reaper.len() > 2 {
            p.push("TWO LINES AT MOST PER VOICE".into());
        }
        p
    }

    /// A file name from the chamber's name.
    pub fn file_stem(&self) -> String {
        let s: String = self
            .name
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let s = s.trim_matches('-').to_string();
        if s.is_empty() {
            "chamber".into()
        } else {
            s
        }
    }
}

/// The ten chambers of Deep Storage, embedded in the program.
pub const BUILTIN: [&str; 10] = [
    include_str!("../../assets/chambers/01.txt"),
    include_str!("../../assets/chambers/02.txt"),
    include_str!("../../assets/chambers/03.txt"),
    include_str!("../../assets/chambers/04.txt"),
    include_str!("../../assets/chambers/05.txt"),
    include_str!("../../assets/chambers/06.txt"),
    include_str!("../../assets/chambers/07.txt"),
    include_str!("../../assets/chambers/08.txt"),
    include_str!("../../assets/chambers/09.txt"),
    include_str!("../../assets/chambers/10.txt"),
];

/// The recorded solutions, one line per difficulty.
pub const SOLUTIONS: [&str; 10] = [
    include_str!("../../assets/solutions/01.txt"),
    include_str!("../../assets/solutions/02.txt"),
    include_str!("../../assets/solutions/03.txt"),
    include_str!("../../assets/solutions/04.txt"),
    include_str!("../../assets/solutions/05.txt"),
    include_str!("../../assets/solutions/06.txt"),
    include_str!("../../assets/solutions/07.txt"),
    include_str!("../../assets/solutions/08.txt"),
    include_str!("../../assets/solutions/09.txt"),
    include_str!("../../assets/solutions/10.txt"),
];

pub fn builtin(n: usize) -> Chamber {
    Chamber::parse(BUILTIN[n]).unwrap_or_else(|e| panic!("chamber {}: {e}", n + 1))
}

/// The recorded solution of a built-in chamber for a difficulty, as tick
/// commands (empty if there is none).
pub fn solution(n: usize, d: Difficulty) -> Vec<super::sim::Cmd> {
    let key = d.name().to_ascii_lowercase();
    SOLUTIONS[n]
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{key}:")))
        .map(super::sim::decode)
        .unwrap_or_default()
}

/// The chambers saved by the editor, sorted by name.
pub fn user_chambers() -> Vec<(std::path::PathBuf, Result<Chamber, String>)> {
    let mut v: Vec<_> = std::fs::read_dir(crate::config::chambers_dir())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .map(|p| {
            let c = std::fs::read_to_string(&p)
                .map_err(|e| e.to_string())
                .and_then(|t| Chamber::parse(&t));
            (p, c)
        })
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_chamber_parses_and_validates() {
        for n in 0..10 {
            let c = builtin(n);
            assert!(
                c.validate().is_empty(),
                "chamber {}: {:?}",
                n + 1,
                c.validate()
            );
        }
        // They grow: the first fits a screen, the last is many.
        let sizes: Vec<usize> = (0..10).map(|n| builtin(n).w * builtin(n).h).collect();
        assert!(sizes.windows(2).all(|w| w[0] < w[1]), "{sizes:?}");
        assert!(builtin(0).w <= 20 && builtin(0).h <= 12);
        assert!(builtin(9).w * builtin(9).h >= 20 * 12 * 8);
    }

    #[test]
    fn text_round_trips() {
        let mut c = Chamber::blank(20, 12);
        c.name = "ROUND TRIP".into();
        c.echo = vec!["HELLO".into()];
        c.static_says = vec!["NOISE".into()];
        c.tip = vec!["DIG".into()];
        c.bells = vec!["swap".into(), "gravity".into()];
        c.dark = true;
        c.map[25] = b'*';
        let back = Chamber::parse(&c.to_text()).unwrap();
        assert_eq!(back, c);
        for n in 0..10 {
            let c = builtin(n);
            assert_eq!(Chamber::parse(&c.to_text()).unwrap(), c);
        }
    }

    #[test]
    fn validation_finds_the_problems() {
        let mut c = Chamber::blank(20, 12);
        c.quota = [1, 1, 1];
        c.map[30] = b'*';
        assert!(c.validate().is_empty(), "{:?}", c.validate());
        let mut two = c.clone();
        two.map[40] = b'P';
        assert!(two.validate().iter().any(|p| p.contains("STARTS")));
        let mut none = c.clone();
        none.map.iter_mut().for_each(|m| {
            if *m == b'X' {
                *m = b'.'
            }
        });
        assert!(none.validate().iter().any(|p| p.contains("NO EXIT")));
        let mut greedy = c.clone();
        greedy.quota = [5, 5, 5];
        assert!(greedy.validate().iter().any(|p| p.contains("REACHABLE")));
        let mut walled = c.clone();
        // Seal the exit in bedrock.
        let (x, y) = (18, 10);
        for (dx, dy) in [(-1, 0), (0, -1), (-1, -1)] {
            walled.map[(y + dy) as usize * 20 + (x + dx) as usize] = b'W';
        }
        assert!(walled
            .validate()
            .iter()
            .any(|p| p.contains("CANNOT BE REACHED")));
        let mut pipe = c.clone();
        pipe.map[50] = b'3';
        assert!(pipe.validate().iter().any(|p| p.contains("PIPE 3")));
        let mut edge = c.clone();
        edge.map[0] = b'.';
        assert!(edge.validate().iter().any(|p| p.contains("EDGE")));
        let tiny = Chamber::blank(4, 4);
        assert_eq!((tiny.w, tiny.h), (MIN_W, MIN_H));
        let mut big = c.clone();
        big.w = 200;
        assert!(!big.validate().is_empty());
        let mut q = c.clone();
        q.quota = [0, 1, 1];
        assert!(q.validate().iter().any(|p| p.contains("QUOTA")));
        let mut daemon = c.clone();
        daemon.map[65] = b'd';
        daemon.quota = [10, 10, 10];
        assert!(daemon.validate().is_empty(), "a daemon is nine bits");
    }

    #[test]
    fn short_rows_are_padded_and_headers_parse() {
        let c = Chamber::parse(
            "name: x\nquota: 3\ntime: 100 90 80\nbells: swap, wake\nmap:\nWWW\nW P\nWWW\n",
        )
        .unwrap();
        assert_eq!(c.quota, [2, 3, 3]);
        assert_eq!(c.time, [100, 90, 80]);
        assert_eq!(c.bells, vec!["swap", "wake"]);
        assert_eq!((c.w, c.h), (3, 3));
        assert!(Chamber::parse("name: x\n").is_err());
        assert!(Chamber::parse("bogus: 1\nmap:\nW\n").is_err());
    }
}
