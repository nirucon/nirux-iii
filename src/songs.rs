//! The NIRUX III soundtrack, composed for this game: driving C64 tunes in
//! minor keys, bouncing arpeggio chords, plucked runs and the hero's call
//! from NIRUX (D, A, up to D, then the fall) on the saw, clearer and
//! brighter the more of ECHO comes back. Voice 1 plays bass and drums,
//! voice 2 chords or an echo of the lead, voice 3 the lead.
use crate::music::{Instr, Pitch, Song, SongB, Step};
use crate::synth::{Wave, BP, LP};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SongId {
    Title,
    Legend,
    Dig,
    Fall,
    Echoes,
    Bells,
    Dark,
    Static,
    Shard,
    GameOver,
    Ending,
    Editor,
}

pub const ALL: &[SongId] = &[
    SongId::Title,
    SongId::Legend,
    SongId::Dig,
    SongId::Fall,
    SongId::Echoes,
    SongId::Bells,
    SongId::Dark,
    SongId::Static,
    SongId::Shard,
    SongId::GameOver,
    SongId::Ending,
    SongId::Editor,
];

impl SongId {
    pub fn name(self) -> &'static str {
        match self {
            SongId::Title => "title",
            SongId::Legend => "legend",
            SongId::Dig => "dig",
            SongId::Fall => "fall",
            SongId::Echoes => "echoes",
            SongId::Bells => "bells",
            SongId::Dark => "dark",
            SongId::Static => "static",
            SongId::Shard => "shard",
            SongId::GameOver => "gameover",
            SongId::Ending => "ending",
            SongId::Editor => "editor",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            SongId::Title => "Chambers of Doom (title theme)",
            SongId::Legend => "Deep Storage (the prologue)",
            SongId::Dig => "Dig (chambers 1 and 2)",
            SongId::Fall => "Falling Memory (chambers 3 and 4)",
            SongId::Echoes => "Echoes (chambers 5 and 6)",
            SongId::Dark => "Visor Light (chamber 7)",
            SongId::Bells => "Cron (chambers 8 and 9)",
            SongId::Static => "The Static (chamber 10)",
            SongId::Shard => "A Shard (chamber clear)",
            SongId::GameOver => "Silence (game over)",
            SongId::Ending => "Whole (the ending)",
            SongId::Editor => "Workbench (the editor)",
        }
    }
    pub fn from_name(s: &str) -> Option<SongId> {
        ALL.iter().copied().find(|i| i.name() == s)
    }
}

// Instrument numbers used by every song.
const BASS: u8 = 0;
const KICK: u8 = 1;
const SNARE: u8 = 2;
const HAT: u8 = 3;
const ARP: u8 = 4;
const LEAD: u8 = 5;
const ECHO: u8 = 6;
const PAD: u8 = 7;
const SAW: u8 = 8;
const PLUCK: u8 = 9;
const DR: [u8; 3] = [KICK, SNARE, HAT];

fn st(wave: Wave, pitch: Pitch, ticks: u8) -> Step {
    Step { wave, pitch, ticks }
}

/// The instrument set; `bright` opens the bass filter envelope wider.
fn kit(bright: f32) -> Vec<Instr> {
    use Wave::*;
    vec![
        // 0 bass: pulse through the low-pass filter, a snappy envelope.
        Instr {
            wave: Pulse,
            adsr: [0, 8, 9, 4],
            pw: 0.28,
            pwm: 0.012,
            filter: true,
            fenv: Some((3.2 * bright, 1.0, 9)),
            vol: 1.0,
            ..Default::default()
        },
        // 1 kick: a noise click, then a falling triangle.
        Instr {
            wave: Tri,
            adsr: [0, 6, 0, 2],
            prog: vec![st(Noise, Pitch::Abs(96.0), 1), st(Tri, Pitch::Abs(57.0), 1)],
            slide: -3.2,
            vol: 1.25,
            ..Default::default()
        },
        // 2 snare: noise, a pulse body, then darker noise.
        Instr {
            wave: Noise,
            adsr: [0, 7, 0, 3],
            prog: vec![
                st(Noise, Pitch::Abs(104.0), 1),
                st(Pulse, Pitch::Abs(57.0), 1),
                st(Noise, Pitch::Abs(94.0), 1),
            ],
            slide: -0.35,
            pw: 0.4,
            vol: 1.0,
            ..Default::default()
        },
        // 3 hi-hat.
        Instr {
            wave: Noise,
            adsr: [0, 3, 0, 1],
            prog: vec![st(Noise, Pitch::Abs(124.0), 1)],
            vol: 0.5,
            gate: 1,
            ..Default::default()
        },
        // 4 arpeggio chord: the shimmering SID chord.
        Instr {
            wave: Pulse,
            adsr: [0, 9, 7, 7],
            pw: 0.22,
            pwm: 0.006,
            vol: 0.62,
            ..Default::default()
        },
        // 5 lead: pulse with a slowly turning width and delayed vibrato.
        Instr {
            wave: Pulse,
            adsr: [1, 9, 10, 8],
            pw: 0.42,
            pwm: 0.004,
            vib: (14, 0.3, 8.0),
            vol: 1.1,
            ..Default::default()
        },
        // 6 echo of the lead, softer.
        Instr {
            wave: Pulse,
            adsr: [1, 9, 8, 8],
            pw: 0.3,
            pwm: 0.004,
            vib: (14, 0.3, 8.0),
            vol: 0.42,
            ..Default::default()
        },
        // 7 pad: a slow triangle.
        Instr {
            wave: Tri,
            adsr: [9, 10, 12, 10],
            vib: (30, 0.15, 10.0),
            vol: 1.1,
            ..Default::default()
        },
        // 8 saw lead for the big moments.
        Instr {
            wave: Saw,
            adsr: [1, 9, 11, 8],
            vib: (12, 0.32, 8.0),
            vol: 0.85,
            ..Default::default()
        },
        // 9 pluck: short bright pulse for runs.
        Instr {
            wave: Pulse,
            adsr: [0, 6, 4, 5],
            pw: 0.5,
            pwm: 0.01,
            vol: 0.8,
            ..Default::default()
        },
    ]
}

pub fn build(id: SongId) -> Song {
    match id {
        SongId::Title => title(),
        SongId::Legend => legend(),
        SongId::Dig => dig(),
        SongId::Fall => fall(),
        SongId::Echoes => echoes(),
        SongId::Bells => bells(),
        SongId::Dark => dark(),
        SongId::Static => static_song(),
        SongId::Shard => shard(),
        SongId::GameOver => game_over(),
        SongId::Ending => ending(),
        SongId::Editor => editor(),
    }
}

/// "Chambers of Doom": D minor. A bouncing arpeggio intro over a pumping
/// bass, then the hero's call on the saw with its echo, a plucked run
/// down into the chambers, and the call again an octave up.
fn title() -> Song {
    let mut b = SongB::new("title", 5, kit(1.0));
    b.song.res = 0.55;
    let intro = "Dm:16 Bb:16 C:16 A:16";
    b.cutoff(0, 300.0).cutoff(63, 2200.0);
    b.groove(0, intro, "b.b.o.b.b.b.o.b.", 2, BASS, DR);
    b.groove(1, intro, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("call");
    let call = "Dm:16 Bb:16 F:16 C:16 Dm:16 Bb:16 Gm:16 A:16";
    b.cutoff(at, 1900.0).cutoff(at + 127, 2800.0);
    b.groove(0, call, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d5:4 a5:4 d6:8 | f6:4 d6:4 bb5:8 | a5:4 c6:4 f6:8 | e6:6 d6:2 c6:8 |
         d5:4 a5:4 d6:8 | f6:4 g6:4 d6:8 | bb5:4 d6:4 g6:8 | a6:12 c#6:4",
    );
    b.echo(2, 1, at, 128, 3, ECHO);
    let at = b.sync("dig");
    let dig = "Gm:16 Dm:16 Bb:16 A:16 Gm:16 Dm:16 Eb:16 A7:16";
    b.cutoff(at, 2400.0);
    b.groove(0, dig, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.groove(1, dig, "C.c.C.c.C.c.C.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "g5:2 bb5:2 d6:4 g6:4 f6:4 | f6:4 e6:2 d6:2 a5:8 | bb5:4 d6:4 f6:6 eb6:2 | e6:12 c#6:4 |
         d6:4 bb5:2 g5:2 d6:4 g6:4 | a6:4 f6:4 d6:8 | g6:4 eb6:4 bb5:4 g5:4 | a5:8 c#6:4 e6:4",
    );
    let at = b.sync("run");
    let run = "Dm:16 Bb:16 Gm:16 A:16";
    b.cutoff(at, 1200.0).cutoff(at + 63, 3000.0);
    b.groove(0, run, "K...b...S...b..o", 2, BASS, DR);
    b.groove(1, run, "c...............", 4, ARP, DR);
    b.mel(
        2,
        PLUCK,
        "d6 a5 f5 d5 a5 f5 d5 a4 f5 d5 a4 f4 d5 a4 f4 d4 |
         bb5 f5 d5 bb4 f5 d5 bb4 f4 d5 bb4 f4 d4 bb4 f4 d4 bb3 |
         g4 bb4 d5 g5 bb5 d6 g6 bb6 g6 d6 bb5 g5 d5 bb4 g4 d4 |
         a4 c#5 e5 a5 c#6 e6 a6 c#7 a6 e6 c#6 a5 e5 c#5 a4 e4",
    );
    let at = b.sync("high");
    let high = "Dm:16 Bb:16 F:16 A:16";
    b.cutoff(at, 2600.0);
    b.groove(0, high, "KobobSobKobobSoS", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d6:4 a6:4 d7:8 | f7:4 d7:4 bb6:8 | a6:4 c7:4 f7:8 | e7:12 c#7:4",
    );
    b.echo(2, 1, at, 64, 3, ECHO);
    b.finish()
}

/// "Deep Storage": the prologue. A minor, slow and far away: the call as
/// a broken signal, a pad that never quite resolves.
fn legend() -> Song {
    let mut b = SongB::new("legend", 8, kit(0.7));
    b.song.res = 0.65;
    let dark = "Am:16 F:16 Dm:16 E:16";
    b.cutoff(0, 200.0).cutoff(64, 1200.0);
    b.groove(0, dark, "b...............", 2, BASS, DR);
    b.groove(1, dark, "c...............", 4, ARP, DR);
    b.mel(2, PAD, "e5:16 | c5:16 | a4:16 | g#4:16");
    b.mark_loop();
    let at = b.sync("call");
    let call = "Am:16 F:16 C:16 G:16 Am:16 F:16 Dm:16 E:16";
    b.cutoff(at, 1000.0).cutoff(at + 127, 1800.0);
    b.groove(0, call, "K.......S.......", 2, BASS, DR);
    b.mel(
        2,
        LEAD,
        "a4:4 e5:4 a5:8 | c6:4 a5:4 f5:4 r:4 | e5:4 g5:4 c6:8 | b5:6 a5:2 r:8 |
         a4:4 e5:4 a5:8 | c6:4 r:4 a5:8 | f5:4 a5:4 d6:8 | e6:12 b5:4",
    );
    b.echo(2, 1, at, 128, 4, ECHO);
    b.finish()
}

/// "Dig": G minor, chambers 1 and 2. Bouncing, busy and bright: an
/// arpeggio that never stops and a lead that hops like a shovel.
fn dig() -> Song {
    let mut b = SongB::new("dig", 5, kit(1.1));
    b.song.res = 0.5;
    let intro = "Gm:16 F:16 Eb:16 D:16";
    b.cutoff(0, 600.0).cutoff(63, 2400.0);
    b.groove(0, intro, "K.bbS.bbK.bbS.bb", 2, BASS, DR);
    b.groove(1, intro, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("a");
    let a = "Gm:16 F:16 Eb:16 D:16 Gm:16 F:16 Cm:16 D7:16";
    b.cutoff(at, 2000.0);
    b.groove(0, a, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.groove(1, a, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "g5:2 r:2 g5:2 bb5:2 d6:4 c6:4 | a5:2 r:2 a5:2 c6:2 f6:4 d6:4 |
         eb6:4 d6:2 c6:2 bb5:4 g5:4 | f#5:8 a5:4 d6:4 |
         g5:2 r:2 g5:2 bb5:2 d6:4 g6:4 | f6:4 d6:4 c6:4 a5:4 |
         c6:4 eb6:4 g6:4 eb6:4 | d6:12 f#5:4",
    );
    let at = b.sync("b");
    let bb = "Eb:16 F:16 Gm:16 D:16";
    b.cutoff(at, 2700.0);
    b.groove(0, bb, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.mel(
        2,
        PLUCK,
        "eb6 bb5 g5 eb5 g5 bb5 eb6 g6 f6 c6 a5 f5 a5 c6 f6 a6 |
         g6 d6 bb5 g5 bb5 d6 g6 bb6 a6 g6 f6 d6 bb5 a5 g5 d5 |
         eb6 g6 bb6 g6 eb6 bb5 g5 bb5 f6 a6 c7 a6 f6 c6 a5 c6 |
         d6 f#6 a6 d7 a6 f#6 d6 a5 f#5 a5 d6 f#6 a6 f#6 d6 a5",
    );
    b.echo(2, 1, at, 64, 2, ECHO);
    let at = b.sync("c");
    let c = "Gm:16 Bb:16 F:16 D:16";
    b.cutoff(at, 1600.0).cutoff(at + 63, 2800.0);
    b.groove(0, c, "K.bbS.bbK.bbS.bb", 2, BASS, DR);
    b.groove(1, c, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        SAW,
        "g5:2 d6:2 g6:4 bb6:2 g6:2 eb6:4 | d6:2 f6:2 bb6:4 a6:4 f6:4 |
         c6:2 f6:2 a6:4 c7:4 a6:4 | f#6:8 a6:4 d7:4",
    );
    b.finish()
}

/// "Falling Memory": C minor, chambers 3 and 4. Heavier: a bass that
/// steps down like blocks landing, and a long saw line over it.
fn fall() -> Song {
    let mut b = SongB::new("fall", 6, kit(1.0));
    b.song.res = 0.6;
    let intro = "Cm:16 Ab:16 Fm:16 G:16";
    b.cutoff(0, 300.0).cutoff(63, 1700.0);
    b.groove(0, intro, "K...b...S...b...", 2, BASS, DR);
    b.groove(1, intro, "c...c...c...c...", 4, ARP, DR);
    b.mel(2, PAD, "g5:16 | eb5:16 | c5:16 | b4:16");
    b.mark_loop();
    let at = b.sync("a");
    let a = "Cm:16 Bb:16 Ab:16 G:16 Cm:16 Bb:16 Ab:16 G7:16";
    b.cutoff(at, 1800.0);
    b.groove(0, a, "K.bbS.bbK.bbS.bo", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "c6:6 bb5:2 g5:8 | d6:6 c6:2 bb5:8 | c6:4 eb6:4 ab6:4 g6:4 | g6:12 d6:4 |
         eb6:6 d6:2 c6:8 | f6:6 eb6:2 d6:8 | eb6:4 c6:4 ab5:4 c6:4 | b5:16",
    );
    b.echo(2, 1, at, 128, 4, ECHO);
    let at = b.sync("b");
    let bb = "Fm:16 Cm:16 Ab:16 G:16";
    b.cutoff(at, 2400.0);
    b.groove(0, bb, "KobobSobKobobSoS", 2, BASS, DR);
    b.groove(1, bb, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "f5:2 ab5:2 c6:4 f6:4 ab6:4 | g6:4 eb6:4 c6:8 | ab5:2 c6:2 eb6:4 ab6:4 c7:4 | b6:8 g6:4 d6:4",
    );
    b.finish()
}

/// "Echoes": F sharp minor, chambers 5 and 6. ECHO's voice coming back:
/// every lead note answered a beat later, a pad underneath.
fn echoes() -> Song {
    let mut b = SongB::new("echoes", 6, kit(0.9));
    b.song.res = 0.65;
    b.song.mode = LP | BP;
    let intro = "F#m:16 D:16 E:16 C#:16";
    b.cutoff(0, 400.0).cutoff(63, 1600.0);
    b.groove(0, intro, "b.......b.......", 2, BASS, DR);
    b.groove(1, intro, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(2, PAD, "c#6:16 | a5:16 | b5:16 | g#5:16");
    b.mark_loop();
    let at = b.sync("a");
    let a = "F#m:16 D:16 A:16 E:16 F#m:16 D:16 Bm:16 C#7:16";
    b.cutoff(at, 1700.0).cutoff(at + 127, 2300.0);
    b.groove(0, a, "K..bS..bK..bS.bo", 2, BASS, DR);
    b.mel(
        2,
        LEAD,
        "f#5:4 c#6:4 f#6:6 e6:2 | d6:4 a5:4 f#5:8 | e5:4 a5:4 c#6:6 b5:2 | b5:12 g#5:4 |
         f#5:4 c#6:4 f#6:4 a6:4 | g#6:4 f#6:4 d6:8 | b5:4 d6:4 f#6:6 e6:2 | e#6:16",
    );
    b.echo(2, 1, at, 128, 3, ECHO);
    let at = b.sync("b");
    let bb = "Bm:16 F#m:16 G:16 C#:16";
    b.cutoff(at, 2200.0);
    b.groove(0, bb, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.groove(1, bb, "C.c.C.c.C.c.C.c.", 4, ARP, DR);
    b.mel(
        2,
        PLUCK,
        "b5 d6 f#6 b6 f#6 d6 b5 f#5 b5 d6 f#6 d6 b5 f#5 d5 f#5 |
         f#5 a5 c#6 f#6 c#6 a5 f#5 c#5 f#5 a5 c#6 a5 f#5 c#5 a4 c#5 |
         g5 b5 d6 g6 d6 b5 g5 d5 g5 b5 d6 b5 g5 d5 b4 d5 |
         c#6 e#6 g#6 c#7 g#6 e#6 c#6 g#5 c#6 e#6 g#6 e#6 c#6 g#5 e#5 g#5",
    );
    let at = b.sync("c");
    let c = "D:16 E:16 C#m:16 F#m:16";
    b.cutoff(at, 900.0).cutoff(at + 63, 2000.0);
    b.groove(0, c, "b.......b...b...", 2, BASS, DR);
    b.mel(2, PAD, "a5:8 f#5:8 | b5:8 g#5:8 | c#6:8 e6:8 | f#6:16");
    b.echo(2, 1, at, 64, 4, ECHO);
    b.finish()
}

/// "Visor Light": E minor, the dark chamber. Sparse: a heartbeat bass,
/// a lone pluck that reaches into the dark, the call far off.
fn dark() -> Song {
    let mut b = SongB::new("dark", 7, kit(0.75));
    b.song.res = 0.7;
    let a = "Em:16 C:16 Am:16 B:16";
    b.cutoff(0, 250.0).cutoff(63, 900.0);
    b.groove(0, a, "K..b............", 2, BASS, DR);
    b.groove(1, a, "c.......c.......", 4, ARP, DR);
    b.mel(2, PAD, "b5:16 | g5:16 | e5:16 | d#5:16");
    b.mark_loop();
    let at = b.sync("a");
    let a2 = "Em:16 C:16 Am:16 B:16 Em:16 C:16 D:16 B7:16";
    b.cutoff(at, 1100.0).cutoff(at + 127, 1500.0);
    b.groove(0, a2, "K..b....K..b....", 2, BASS, DR);
    b.mel(
        2,
        PLUCK,
        "e5:2 r:2 b5:2 r:2 e6:4 r:4 | g6:2 r:2 e6:2 r:2 c6:8 | a5:2 r:2 c6:2 e6:2 a6:8 | f#6:4 d#6:4 b5:8 |
         e5:4 b5:4 e6:8 | g6:4 a6:4 e6:8 | d6:4 f#6:4 a6:8 | b6:12 r:4",
    );
    b.echo(2, 1, at, 128, 4, ECHO);
    let at = b.sync("b");
    let b2 = "Am:16 Em:16 C:16 B7:16";
    b.cutoff(at, 900.0).cutoff(at + 63, 1700.0);
    b.groove(0, b2, "K..b....K..b..b.", 2, BASS, DR);
    b.groove(1, b2, "c.......c.......", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "a5:6 c6:2 e6:8 | g6:6 f#6:2 e6:8 | c6:4 e6:4 g6:6 f#6:2 | d#6:12 b5:4",
    );
    b.finish()
}

/// "Cron": B minor, chambers 8 and 9. A ticking hi-hat clock, a bell
/// chord on every downbeat and a march that keeps time.
fn bells() -> Song {
    let mut b = SongB::new("bells", 5, kit(1.15));
    b.song.res = 0.5;
    let intro = "Bm:16 G:16 A:16 F#:16";
    b.cutoff(0, 500.0).cutoff(63, 2000.0);
    b.groove(0, intro, "KHbHSHbHKHbHSHbH", 2, BASS, DR);
    b.groove(1, intro, "C...............", 4, PLUCK, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("a");
    let a = "Bm:16 G:16 D:16 A:16 Bm:16 G:16 Em:16 F#7:16";
    b.cutoff(at, 2100.0);
    b.groove(0, a, "KHboSHboKHboSHbo", 2, BASS, DR);
    b.groove(1, a, "C...c...c...c...", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "b5:4 f#6:4 b6:4 a6:2 g6:2 | g6:4 d6:4 b5:8 | a5:4 d6:4 f#6:6 e6:2 | e6:12 c#6:4 |
         b5:4 d6:4 f#6:4 b6:4 | a6:4 g6:4 d6:8 | e6:4 g6:4 b6:6 a6:2 | a#6:16",
    );
    let at = b.sync("b");
    let bb = "Em:16 Bm:16 C:16 F#:16";
    b.cutoff(at, 2600.0);
    b.groove(0, bb, "KHobSHobKHobSHoS", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "e6:6 f#6:2 g6:8 | f#6:6 e6:2 d6:8 | e6:4 g6:4 c7:8 | a#6:12 f#6:4",
    );
    b.echo(2, 1, at, 64, 3, ECHO);
    let at = b.sync("c");
    let c = "G:16 A:16 F#m:16 Bm:16 G:16 A:16 F#:16 F#7:16";
    b.cutoff(at, 1800.0).cutoff(at + 127, 2600.0);
    b.groove(0, c, "KHboSHboKHboSHbo", 2, BASS, DR);
    b.groove(1, c, "C...C...C...C...", 4, PLUCK, DR);
    b.mel(
        2,
        LEAD,
        "d6:4 b5:4 g5:8 | e6:4 c#6:4 a5:8 | f#6:4 a6:4 c#7:8 | b6:12 f#6:4 |
         g6:6 f#6:2 e6:8 | a6:6 g6:2 f#6:8 | e6:4 f#6:4 a#6:8 | f#6:16",
    );
    b.finish()
}

/// "The Static": D minor, the last chamber. Fast and hammering: the hero's
/// call in the dark, broken by the noise, then whole.
fn static_song() -> Song {
    let mut b = SongB::new("static", 4, kit(1.3));
    b.song.res = 0.5;
    let intro = "Dm:16 Eb:16 Dm:16 C#o:16";
    b.cutoff(0, 400.0).cutoff(63, 2600.0);
    b.groove(0, intro, "KobobSobKobobSoS", 2, BASS, DR);
    b.groove(1, intro, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        SAW,
        "d5:4 a5:4 d6:8 | eb6:4 d6:4 bb5:8 | d5:4 a5:4 d6:8 | c#6:16",
    );
    b.mark_loop();
    let at = b.sync("a");
    let a = "Dm:16 Bb:16 Gm:16 A:16 Dm:16 Bb:16 Eb:16 A7:16";
    b.cutoff(at, 2400.0).cutoff(at + 127, 3200.0);
    b.groove(0, a, "KobobSobKobobSoS", 2, BASS, DR);
    b.groove(1, a, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "d6:2 d6:2 f6:4 a6:4 d7:4 | c7:4 bb6:4 f6:8 | g6:4 bb6:4 d7:4 bb6:4 | a6:12 c#6:4 |
         d6:2 d6:2 f6:4 a6:4 f6:4 | g6:4 f6:4 d6:8 | eb6:4 g6:4 bb6:4 g6:4 | a6:16",
    );
    let at = b.sync("call");
    let call = "Dm:16 Bb:16 F:16 A:16";
    b.cutoff(at, 3000.0);
    b.groove(0, call, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d5:4 a5:4 d6:8 | f6:4 d6:4 bb5:8 | a5:4 c6:4 f6:8 | e6:6 c#6:2 a5:8",
    );
    b.echo(2, 1, at, 64, 2, ECHO);
    let at = b.sync("run");
    let run = "Gm:16 Dm:16 Eb:16 A:16";
    b.cutoff(at, 1400.0).cutoff(at + 63, 3400.0);
    b.groove(0, run, "KobobSobKobobSoS", 2, BASS, DR);
    b.groove(1, run, "C.c.C.c.C.c.C.c.", 4, ARP, DR);
    b.mel(
        2,
        PLUCK,
        "g5 bb5 d6 g6 bb6 g6 d6 bb5 g5 d6 g6 bb6 d7 bb6 g6 d6 |
         d5 f5 a5 d6 f6 a6 f6 d6 a5 d6 f6 a6 d7 a6 f6 d6 |
         eb5 g5 bb5 eb6 g6 bb6 g6 eb6 bb5 eb6 g6 bb6 eb7 bb6 g6 eb6 |
         a5 c#6 e6 a6 c#7 a6 e6 c#6 a5 e6 a6 c#7 e7 c#7 a6 e6",
    );
    let at = b.sync("break");
    let br = "Dm:16 C#o:16 Dm:16 A:16";
    b.cutoff(at, 600.0).cutoff(at + 63, 2600.0);
    b.groove(0, br, "K.......K.......", 2, BASS, DR);
    b.groove(1, br, "c...c...c...c...", 4, ARP, DR);
    b.mel(2, SAW, "d6:8 a5:8 | c#6:8 e6:8 | f6:8 d6:8 | e6:12 c#6:4");
    b.finish()
}

/// "A Shard": D major, a short fanfare when a chamber is cleared: the
/// call, bright for once.
fn shard() -> Song {
    let mut b = SongB::new("shard", 5, kit(1.3));
    b.song.res = 0.4;
    b.song.mode = LP | BP;
    b.cutoff(0, 2600.0);
    let ch = "D:8 Bb:8 C:8 D:24";
    b.groove(0, "D:8 Bb:8 C:8", "K.o.S.o.", 2, BASS, DR);
    b.groove(0, "D:24", "K...............o.......", 2, BASS, DR);
    b.groove(1, ch, "C.......", 4, ARP, DR);
    b.mel(
        2,
        SAW,
        "d5:2 a5:2 d6:4 | f6:2 d6:2 bb5:4 | c6:2 e6:2 g6:4 | f#6:4 a6:4 d7:12 r:4",
    );
    b.finish()
}

fn game_over() -> Song {
    let mut b = SongB::new("gameover", 8, kit(0.8));
    b.song.res = 0.6;
    b.song.mode = LP;
    b.cutoff(0, 1600.0).cutoff(80, 350.0);
    let ch = "Dm:16 Bb:16 Gm:16 A:16 Dm:32";
    b.groove(0, ch, "b.......b.......", 2, BASS, DR);
    b.groove(1, ch, "c...............", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "a5:8 f5:8 | f5:8 d5:8 | g5:8 bb5:8 | a5:12 c#5:4 | d5:28 r:4",
    );
    b.finish()
}

/// "Whole": the ending. D minor turning to D major: ECHO is whole again,
/// and the call is sung all the way up and resolved.
fn ending() -> Song {
    let mut b = SongB::new("ending", 6, kit(1.0));
    b.song.res = 0.5;
    let intro = "Dm:16 Bb:16 F:16 A:16";
    b.cutoff(0, 400.0).cutoff(63, 1800.0);
    b.groove(0, intro, "b.......o.......", 2, BASS, DR);
    b.groove(1, intro, "c...............", 4, ARP, DR);
    b.mel(2, PAD, "f5:16 | d5:16 | c5:16 | c#5:16");
    b.mark_loop();
    let at = b.sync("a");
    let a = "Dm:16 Bb:16 F:16 C:16 G:16 Bb:16 A:16 D:16";
    b.cutoff(at, 1900.0).cutoff(at + 127, 2600.0);
    b.groove(0, a, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d5:4 a5:4 d6:8 | f6:4 d6:4 bb5:8 | a5:4 c6:4 f6:8 | e6:6 d6:2 c6:8 |
         d6:4 g6:4 b6:8 | bb6:4 a6:4 f6:8 | e6:4 g6:4 c#7:8 | d7:16",
    );
    b.echo(2, 1, at, 128, 3, ECHO);
    let at = b.sync("b");
    let bb = "D:16 G:16 Bm:16 A:16 D:16 G:16 A:16 D:16";
    b.cutoff(at, 2600.0);
    b.groove(0, bb, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.groove(1, bb, "C.c.C.c.C.c.C.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "f#6:4 a6:4 d7:8 | b6:4 g6:4 d6:8 | f#6:4 b6:4 d7:6 c#7:2 | c#7:12 a6:4 |
         d6:4 f#6:4 a6:8 | g6:4 b6:4 d7:8 | e7:6 d7:2 c#7:8 | d7:16",
    );
    b.finish()
}

/// "Workbench": the editor. C minor and patient, for building.
fn editor() -> Song {
    let mut b = SongB::new("editor", 7, kit(0.8));
    b.song.res = 0.6;
    b.mark_loop();
    let a = "Cm:16 Ab:16 Eb:16 Bb:16 Cm:16 Ab:16 Fm:16 G:16";
    b.cutoff(0, 900.0).cutoff(127, 1400.0);
    b.groove(0, a, "b...o...b...o...", 2, BASS, DR);
    b.groove(1, a, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        PAD,
        "g5:16 | ab5:16 | g5:16 | f5:16 | eb5:16 | c5:16 | ab5:16 | b5:16",
    );
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn songs_are_well_formed() {
        for &id in ALL {
            let s = build(id);
            assert!(s.problems.is_empty(), "{id:?}: {:?}", s.problems);
            assert!(s.rows() >= 32, "{id:?}");
            assert!(s.seconds() > 4.0, "{id:?}");
            assert_eq!(SongId::from_name(id.name()), Some(id));
        }
        assert!(build(SongId::Title).seconds() > 40.0);
        assert!(build(SongId::Title).loop_row.is_some());
        assert!(build(SongId::GameOver).loop_row.is_none());
        let _ = (BP, LP);
    }
}
