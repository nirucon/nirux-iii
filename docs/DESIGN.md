# NIRUX III - CHAMBERS OF DOOM (design)

**Status:** complete in 0.1.0: the prologue, ten chambers with ECHO's
briefings, the ending, the chamber editor and "Your chambers".

The design of the third NIRUX game: a digging and falling-block puzzle game
in the spirit of the 1980s cave-digging games, set in the NIRUX world and
drawn in the same sixteen C64 colours. Everything is original: the story,
the chambers, the creatures, the rules beyond the genre's basics, the art
and the music. The canon in [LORE.md](LORE.md) applies.

## The story

After NIRUX II, NULL is gone. Then ECHO falls silent: when NULL vanished,
it tore ECHO into shards, and they fell into Deep Storage, the Core's
forgotten memory banks beneath the Undercroft. Its depths are the
Chambers of Doom. Into the void ECHO left seeps the Static, the noise
outside everything.

NIRUX digs down chamber by chamber, collects bits, and brings ECHO's
shards home. ECHO's briefings start as broken noise (`##` in the chamber
files is drawn as flickering static) and grow clearer with every shard,
the reverse of NIRUX II, where the signal faded. The Static speaks in red,
the Reaper once or twice in grey. The last chamber is the Static itself,
and the ending is ECHO whole again.

## How it plays

- **Dig and collect.** NIRUX moves one tile at a time through dirt and
  empty space. Each chamber asks for a number of **bits** (small green
  crystals with the Core diamond's light); when the quota is met, the
  exit, a casket holding ECHO's shard, opens. Taking the shard clears the
  chamber. There is a time limit; what is left becomes points.
- **Take in place.** Fire (or jump) with a direction digs or takes the bit
  next to NIRUX without moving: the classic way to reach under a block.
- **Push.** Holding against a dead block with space behind it pushes it,
  one tile every second tick.
- **The scarf is the life.** Every life lost burns a piece of the scarf,
  on the hero and in the status line. Restarting a chamber from the pause
  menu costs one too. A new piece every 25000 points.
- **Difficulty** changes the quota, the time and how fast the creatures
  move: Easy (fewer bits, more time, half speed), Normal (two thirds
  speed), Hard (more bits, less time, full speed).

## The simulation

A deterministic grid simulation stepped ten times a second, at 60 frames a
second for drawing. Every tick the grid is scanned row by row from the top
(from the bottom while gravity is reversed), left to right, and each thing
acts once where the scan finds it. That is what makes stacks fall apart
and roll the way the old games did. Drawing slides everything between its
old and new tile, so the movement is smooth while the rules stay on the
grid.

| Thing | File | Rules |
| --- | --- | --- |
| Dirt | `.` | NIRUX digs it; nothing else passes it |
| Bedrock | `W` | nothing breaks it; things do not roll off it |
| Memory wall | `#` | explosions break it; things roll off it |
| Dead block | `o` | falls; rolls off blocks, bits and walls; crushes what it falls on; can be pushed |
| Bit | `*` | falls and rolls like a block; NIRUX collects it |
| Exit | `X` | ECHO's shard: opens when the quota is met |
| Orphan | `q` | a wandering process: keeps to its left, explodes next to NIRUX or the Static |
| Daemon | `d` | keeps to its right; crushed or caught in a blast it leaves nine bits |
| Fork | `f` | like an orphan, and splits into two now and then (up to a limit); crushed it leaves a bit |
| The Static | `s` | grows into dirt and empty space, slowly, then faster; shut in so it cannot grow, it breaks into bits; grown too big, it dies into dead blocks |
| Transcoder | `t` | the first block falling onto it wakes it for a while: blocks falling through come out below as bits, bits as blocks |
| Gates | `=` `_` | the cron bells swap them: shut ones open and open ones shut (one with something in it stays open) |
| Cron bell | `B` | a bell on the wall; the bells ring for the whole chamber, two tolls first |
| Pipes | `1`-`9` | the two ends of a number are joined: NIRUX stepping into one comes out past the other; a block falling onto one drops out below the other |
| Cron-bound | `Q` `D` | an orphan or daemon asleep until a bell wakes it; the next bell puts it to sleep again; asleep it is harmless |

A chamber can also be **dark** (only the visor's light shows the chamber,
the open exit shines through) and its bells can **reverse gravity** for a
few seconds.

## The chambers

Ten chambers, each bringing in one new thing, growing from one screen to
many. The first fits a screen; the last is about ten.

| # | Name | Size | New |
| --- | --- | --- | --- |
| 1 | The Silent Bank | 20x11 | digging, bits, falling blocks, the exit |
| 2 | Loose Memory | 26x14 | rolling off blocks and walls, pushing, taking in place |
| 3 | The Orphanage | 32x16 | orphans; blasting memory walls with them |
| 4 | Daemon Vault | 36x18 | daemons in shafts: push a block in for nine bits |
| 5 | Where the Noise Begins | 40x20 | the Static, held in by a row of bits |
| 6 | The Transcoder | 44x22 | the transcoder wall under a row of blocks |
| 7 | The Dark Banks | 50x24 | darkness and the visor's light; pipes through bedrock |
| 8 | The Cron Hall | 56x26 | the cron bells: gates that swap, sleepers that wake |
| 9 | The Fork Garden | 64x30 | forks that split; bells that turn gravity over |
| 10 | The Static Itself | 72x36 | all of it: the Static's heart, daemons, the transcoder, gates, pipes, a fork |

A first clear takes about 45 to 75 minutes. Chamber 1 is gentle; chamber
10 asks for everything but is fair.

## Proof that every chamber can be solved

Every built-in chamber ships a recorded solution for each difficulty in
`assets/solutions/NN.txt`: one letter per tick (`U R D L` move, `u r d l`
take in place, `.` wait), with run lengths. The tests replay them on the
simulation and require the chamber cleared with NIRUX alive. The
recordings were found with a planner (`nirux-iii --solve N`) that walks to
the nearest bit, checks each step a few ticks ahead, and backs up when it
gets stuck; for the chambers where the trick matters (pushing a block onto
a daemon, waking the transcoder, waiting out the Static, the bells' timing)
it follows a short hand-made route in `assets/solutions/NN.route` first.
`tools/chambers.py` writes the chamber files and `tools/record.sh` records
the solutions again after a change.

## The editor

From the main menu: a new chamber of a chosen size (12x8 up to 100x60),
or a copy of one of the ten to learn from. Paint with the arrows and fire,
the mouse, or a pad; set the header fields (name, bits and time per
difficulty, music, look, darkness, bells, the Static's limits, the
transcoder's time, the forks, what ECHO, the Static say and the tips);
check it (one start, one exit, the bedrock edge, sizes, pipes in pairs,
the quota within the bits in reach); try it out straight away; save it to
`~/.local/share/nirux-iii/chambers/`. "Your chambers" plays them.

## Look and sound

- **Pixels:** 320x200 in the C64 palette, 16x16 tiles with double wide
  pixels where the multicolour mode would have had them, six colour sets
  for dirt and walls, raster bars, the hero's portrait on the title.
- **NIRUX** in the chambers is `hero::tiny`: helmet, glowing chevron visor,
  blue suit, red scarf drawn as long as the lives left, the chest diamond,
  and poses for walking, digging (up, ahead, down), pushing and holding up
  the shard.
- **Music:** the same three voice synthesiser and song notation as the
  first two games. Twelve new songs: the title (the hero's call in D
  minor, bouncing), the prologue, five chamber themes (for chambers 1 and
  2, 3 and 4, 5 and 6, 7, 8 and 9, and 10, where the call returns in the
  dark), the shard fanfare, game over, the ending (the call resolved into
  D major) and the editor.
- **Effects:** digging, a bit taken, blocks and bits landing, pushing,
  explosions, the bells and their warning tolls, the gates, the exit
  opening, pipes, forks splitting, the Static breaking, the transcoder and
  the last ten seconds.

## Building it

- This repository, `nirux-iii`, installed as a NIRUX extra like the first
  two games.
- The engine is copied from NIRUX II (not a shared crate): the window and
  CPU scaling into MIT-SHM (RENDER scaling stays opt-in), the framebuffer
  and font, the synthesiser and song notation, the sound output, the
  gamepads and the input. `src/hero.rs` is the canon, only added to.
- New: the grid simulation (`src/game/sim.rs`), the chamber format
  (`chamber.rs`), the tiles (`tiles.rs`), playing (`play.rs`), the
  planner (`solver.rs`) and the editor (`editor.rs`).
