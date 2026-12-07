# NIRUX III - CHAMBERS OF DOOM

The third NIRUX game: an original Commodore 64 style digging and
falling-block puzzle game for the NIRUX desktop. NIRUX, the silent
guardian, digs down through the Chambers of Doom to bring ECHO home, shard
by shard. Sixteen C64 colours, raster bars, smooth scrolling over a
grid of dirt and dead memory, a chamber editor, and a soundtrack played
live by a SID-style synthesiser written for the games.

**Status: the whole game, ten chambers and the editor (0.1.0)** · Part of the [NIRUX](https://github.com/nirucon/nirux) suite · [MIT License](LICENSE)

![NIRUX III title screen](docs/screenshots/title.png)

More screenshots: [the prologue](docs/screenshots/story.png),
[a briefing](docs/screenshots/briefing.png),
[the first chamber](docs/screenshots/chamber1.png),
[the Orphanage](docs/screenshots/chamber3.png),
[the Static](docs/screenshots/chamber5.png),
[the Transcoder](docs/screenshots/chamber6.png),
[a dark chamber](docs/screenshots/dark.png),
[the cron bells](docs/screenshots/bells.png),
[the last chamber](docs/screenshots/chamber10.png),
[the editor](docs/screenshots/editor.png),
[the editor's properties](docs/screenshots/editor-props.png),
[chamber clear](docs/screenshots/clear.png),
[the ending](docs/screenshots/ending.png).

## The story

NULL is gone, and the Undercroft is quiet. Then ECHO falls silent. When
NULL vanished it tore ECHO, the voice of the Core, into shards, and they
fell into Deep Storage: the Core's forgotten memory banks beneath the
Undercroft. Its depths are the Chambers of Doom. Into the void ECHO left
seeps the Static, the noise outside everything.

NIRUX digs down, chamber by chamber. In each one lies a shard of ECHO,
sealed until enough bits are gathered. ECHO's briefings start as broken
noise and grow clearer with every shard brought back. At the bottom waits
the Static itself.

If you have beaten NIRUX II (or the first game) on this computer, NIRUX
III welcomes you back with an extra piece of scarf.

The canon for the hero, the world and the music is
[docs/LORE.md](docs/LORE.md), shared with the first two games. The design
is in [docs/DESIGN.md](docs/DESIGN.md).

## How it plays

Dig through dirt, collect the **bits** a chamber asks for, and the exit
opens: take ECHO's shard to clear the chamber before the time runs out.
Ten chambers, from one screen to about ten, take 45 to 75 minutes the
first time through. Every chamber you reach stays open in **Chamber
select**.

- **Dead blocks fall**, and roll off other blocks, bits and memory walls.
  A falling block crushes whatever it lands on, NIRUX too. Walking under a
  resting block is safe; moving away lets it fall.
- **Push** a block sideways by holding against it when there is room.
- **Take in place:** hold fire (or jump) and press a direction to dig or
  take a bit next to you without moving.
- **Your scarf is your life.** Every life lost burns a piece of it, on the
  hero and in the status line. Restarting a chamber from the pause menu
  costs a piece too.

| Chamber | Name | Size | What is new |
| --- | --- | --- | --- |
| 1 | The Silent Bank | 20x11 | digging, bits, falling blocks |
| 2 | Loose Memory | 26x14 | rolling, pushing, taking in place |
| 3 | The Orphanage | 32x16 | orphans, which explode |
| 4 | Daemon Vault | 36x18 | daemons, nine bits when crushed |
| 5 | Where the Noise Begins | 40x20 | the Static |
| 6 | The Transcoder | 44x22 | the transcoder wall |
| 7 | The Dark Banks | 50x24 | darkness and the visor's light, pipes |
| 8 | The Cron Hall | 56x26 | cron bells, gates, sleepers |
| 9 | The Fork Garden | 64x30 | forks, gravity turned over |
| 10 | The Static Itself | 72x36 | everything |

What lives in Deep Storage:

- **Orphans** wander, keeping to the wall on their left, and explode when
  they touch NIRUX or the Static. A block dropped on one sets it off,
  which breaks memory walls.
- **Daemons** keep to their right. Crushed, they leave nine bits.
- **Forks** split into two every few seconds. Crushed, each leaves a bit.
- **The Static** spreads through dirt and empty space. Shut it in so it
  cannot grow and it breaks into bits; let it grow too big and it dies
  into dead blocks.
- **Transcoder walls** wake when a block falls on them: for a while,
  blocks falling through come out below as bits.
- **Cron bells** toll twice, then ring: gates swap, sleeping creatures wake
  (or fall asleep), or gravity turns over for a few seconds.
- **Pipes** in the bedrock join two places: step into one end and come out
  past the other. Blocks fall through them too.
- In **dark chambers** only the visor's light shows the way. The open exit
  shines through the dark.

Easy, Normal and Hard change the bits wanted, the time and how fast the
creatures move.

## Controls

| Action | Keyboard | Gamepad |
| --- | --- | --- |
| Move, dig | arrows or WASD | left stick or D-pad |
| Take in place | hold Ctrl, X, J, Space, Z or K with a direction | hold A, B or square with a direction |
| Pause (restart, controls, quit) | Esc or P | Start |
| Back | Esc | Select |
| Confirm | Enter | A or Start |
| Fullscreen, mute | F11, M | |

A short tap moves one tile; holding keeps going. PS3, PS4 and PS5, Xbox,
8BitDo and ordinary USB pads work through the kernel's input devices and
can be plugged in at any time. The **Controls** entry in the title and
pause menus shows the same table.

## The chamber editor

**Chamber editor** in the main menu makes a new chamber of the size you
choose (12x8 up to 100x60), or starts from a copy of one of the ten.

| Action | Keys | Mouse, pad |
| --- | --- | --- |
| Move the cursor | arrows or WASD | move the mouse, stick or D-pad |
| Paint the tile (hold and move to paint a line) | Ctrl, X or Space | left button, A |
| Clear a tile | Backspace or Delete | right button |
| Next tile | Shift, Tab, C or `]` (`[` goes back) | wheel, triangle |
| Pick the tile under the cursor | | middle button |
| Tiles by number | 1 dirt, 2 empty, 3 bedrock, 4 wall, 5 block, 6 bit, 7 orphan, 8 daemon, 9 start, 0 exit | |
| Undo | U | |
| Help, save, properties, check, try it out, zoom | F1, F2, F3, F4, F5, F6 | |
| The editor menu | Esc | Start |

**Properties** sets the name, the bits and seconds for each difficulty,
the music, the colours, darkness, the bells and how often they ring, the
Static's limits, the transcoder's time, the forks, what ECHO and the
Static say before the chamber, and two lines of advice. **Check** says
what is missing: one start, one exit, a bedrock edge, pipes in pairs, the
size within limits and enough bits in reach for the quota. **Try it out**
plays the chamber at once and comes back to the editor.

Chambers are saved to `~/.local/share/nirux-iii/chambers/` and played
from **Your chambers** in the main menu (Shift there opens one in the
editor). They are plain text, so they can be shared, and
`nirux-iii --play FILE` plays one directly.

### The chamber format

A header of `key: value` lines (lines starting with `#` are comments),
then `map:` and one character per tile, every row the same length. The
built-in chambers in [assets/chambers](assets/chambers) use the same
format.

```text
# NIRUX III chamber
name: THE SILENT BANK
quota: 6 8 9
time: 150 120 100
music: dig
look: rust
echo: ##.. N#.U# .. #.##..## ..##
tip: DIG WITH THE ARROWS. TAKE THE BITS.
map:
WWWWWWWWWWWWWWWWWWWW
WP.......o....*...oW
W..*.o......o...*..W
...
WWWWWWWWWWWWWWWWWWWW
```

| Key | Value |
| --- | --- |
| `name` | up to 24 characters |
| `quota` | bits to collect: one number (Normal; Easy and Hard follow) or three (Easy, Normal, Hard) |
| `time` | seconds, one number or three like `quota` (10 to 999) |
| `music` | `dig`, `fall`, `echoes`, `bells`, `dark` or `static` |
| `look` | the colours of dirt and walls: `rust`, `moss`, `slate`, `ember`, `ash` or `void` |
| `echo` | a line ECHO says in the briefing (two at most, 32 characters each; `#` shows as noise) |
| `static` | a line the Static says, in red (two at most) |
| `reaper` | a line the Reaper says, in grey (two at most) |
| `tip` | a line of advice under the briefing (two at most) |
| `dark` | `yes` for a dark chamber (default `no`) |
| `bells` | what the cron bells do: `none`, or any of `swap`, `gravity` and `wake` |
| `bell_every` | seconds between bells (5 to 300, default 20) |
| `gravity_time` | seconds gravity stays turned over after a bell (default 3) |
| `static_max` | the Static dies into dead blocks at this many tiles (default 120) |
| `static_fast` | seconds before the Static grows fast (default 40) |
| `transcode` | seconds a woken transcoder works (default 25) |
| `fork_every` | seconds between forks splitting (default 6) |
| `fork_max` | the most forks there can be (default 12) |
| `size` | written by the editor for people reading the file; the map decides |

| Tile | Character |
| --- | --- |
| empty | space |
| dirt | `.` |
| bedrock (the whole edge must be bedrock) | `W` |
| memory wall | `#` |
| dead block | `o` |
| bit | `*` |
| NIRUX's start (exactly one) | `P` |
| the exit (exactly one) | `X` |
| orphan, daemon, fork | `q`, `d`, `f` |
| orphan, daemon asleep until a bell wakes it | `Q`, `D` |
| the Static | `s` |
| transcoder wall | `t` |
| gate, shut at the start or open at the start | `=`, `_` |
| cron bell (a wall that rings) | `B` |
| pipe ends, in pairs | `1` to `9` |

Rules a chamber must keep: 12x8 to 100x60 tiles, one start and one exit,
the exit reachable, every pipe number used exactly twice, and a quota no
bigger than the bits in reach (a daemon counts as nine, a fork as one,
every dead block counts when there is a transcoder, and the Static can
always make more). `nirux-iii --check FILE` checks a file.

## The soundtrack

| Song | Where |
| --- | --- |
| Chambers of Doom | the title theme, D minor, with the hero's call |
| Deep Storage | the prologue, A minor |
| Dig | chambers 1 and 2, G minor, bouncing |
| Falling Memory | chambers 3 and 4, C minor |
| Echoes | chambers 5 and 6, F sharp minor, every note answered |
| Visor Light | chamber 7, E minor, sparse |
| Cron | chambers 8 and 9, B minor, ticking |
| The Static | chamber 10, D minor, the call in the dark |
| A Shard | a chamber cleared |
| Silence | game over |
| Whole | the ending, the call resolved in D major |
| Workbench | the editor |

`nirux-iii --render-wav SONG FILE` writes any of them to a WAV file
(`--list-songs` lists the names).

## Install

NIRUX installs the prebuilt bundle from the GitHub release
(`nirux-iii-VERSION-x86_64-linux.tar.gz`, checked against the SHA-256 that
NIRUX pins): no cargo and no build, a few seconds. To install a
downloaded bundle yourself, unpack it and run
`./install.sh --prebuilt .` in its folder. The steps below build from
source.

Every release also publishes the program, its desktop entry and icon as separate
assets, a `nirux-app` file that tells NIRUX what each one is, and
`SHA256SUMS` over all assets. Newer NIRUX versions install these into a
program generation and update them with small deltas; the bundle stays for
older ones.

On NIRUX:

```sh
nirux extras install nirux-iii
```

From this repository: `./install.sh` builds it with cargo (it offers to
install cargo when it is missing) and installs `nirux-iii`, a desktop
entry and an icon in `~/.local`. `./uninstall.sh` removes them again
(`--purge` also removes the settings, the saved progress and your
chambers).

It needs X11 and nothing else; sound goes through `pw-cat`, `pacat` or
`aplay`.

## Command line

```text
nirux-iii                   play (fullscreen unless the settings say otherwise)
nirux-iii --windowed        play in a window
nirux-iii --chamber N       start a game at chamber N (1 to 10)
nirux-iii --play FILE       play a chamber file
nirux-iii --edit [FILE]     open the chamber editor
nirux-iii --check FILE      check a chamber file
nirux-iii --demo            start in the attract mode
nirux-iii --selftest        play every chamber's recorded solution on every
                            difficulty, without a window or sound, and check
                            the menus and the music
nirux-iii --snap SCREEN FRAMES FILE.ppm
                            write a picture of a screen without a window
                            (see --help for the screens)
nirux-iii --render-wav SONG FILE [SECONDS]
nirux-iii --list-songs
nirux-iii --version
```

## Files

- Settings: `~/.config/nirux-iii/config.toml` (fullscreen, CRT lines, music
  and effect volume, echo, difficulty, the sound command).
- Progress and high scores: `~/.local/share/nirux-iii/save.toml`.
- Your chambers: `~/.local/share/nirux-iii/chambers/*.txt`.
- It reads `~/.local/share/nirux-ii/save.toml` and
  `~/.local/share/nirux-thegame/save.toml` only to see whether an earlier
  game has been beaten.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --release --all-targets -- -D warnings
cargo test --release
sh tests/xvfb.sh target/release/nirux-iii 99
```

The tests replay every built-in chamber's recorded solution on Easy,
Normal and Hard and require it cleared, check the physics rule by rule
(falling, rolling, crushing, explosions, the Static, the transcoder,
pipes, bells, forks), the chamber format and the editor's checks, saving
and loading, take a picture of every screen, and render the songs.
`tests/xvfb.sh` runs the game in a private Xvfb with a temporary home and
the sound going to a file, and paints and saves a chamber in the editor
with the keyboard and the mouse.

The chambers are written by `tools/chambers.py`; after changing one,
`tools/record.sh N` records its solutions again with the planner
(`nirux-iii --solve N`, which follows `assets/solutions/NN.route` first
where a chamber needs a trick). The engine (window, scaling, synthesiser,
gamepads) is copied from NIRUX II, and `src/hero.rs` is the hero's canon.
The code has two dependencies: `x11rb` and `libc`.

## License

MIT. See [LICENSE](LICENSE).
