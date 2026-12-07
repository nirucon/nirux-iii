# Changelog

# NIRUX III 0.1.2

- Releases also publish the program, its desktop entry and icon as separate assets
  with `SHA256SUMS` over every asset and a `nirux-app` descriptor, so
  NIRUX can stage the app into a program generation and update it with
  zstd deltas. The prebuilt bundle and its `.sha256` are still published
  for older NIRUX installers; `tools/bundle.sh` builds and checks both and
  packs the bundle with normalised file modes.

# NIRUX III 0.1.1

Prebuilt.

- Every release now carries a prebuilt x86_64 Linux bundle,
  `nirux-iii-VERSION-x86_64-linux.tar.gz` with its `.sha256`. It is built on
  Debian 12 and needs glibc 2.36 or newer (Debian 12 and 13, Arch, Void
  glibc). NIRUX installs it in seconds instead of building with cargo.
- `./install.sh --prebuilt DIR` installs an unpacked bundle after checking
  every file against its MANIFEST, with the same files and steps as before.
  Plain `./install.sh` still builds from source.
- `tools/bundle.sh` makes the bundle; the release workflow runs it for
  every tag.

# NIRUX III 0.1.0

The first release of NIRUX III - CHAMBERS OF DOOM, the whole game.

- An original C64 style digging and falling-block puzzle game: dig through
  dirt, collect the bits a chamber asks for, and take ECHO's shard at the
  exit before the time runs out. Push blocks, take things in place with
  fire and a direction, and never stand under a falling block.
- A deterministic grid simulation at ten ticks a second, scanned top to
  bottom the way the classic digging games did it, drawn at 60 frames a
  second with everything sliding smoothly between tiles and a camera that
  follows NIRUX.
- Ten chambers in Deep Storage, from one screen to about ten, each
  bringing in something new: falling and rolling, pushing, orphans that
  explode, daemons that leave nine bits, the Static that spreads (shut in
  it breaks into bits, too big it dies into dead blocks), the transcoder
  wall, darkness with only the visor's light, pipes through the bedrock,
  cron bells that swap gates, wake sleepers and turn gravity over, and
  forks that split. The tenth chamber uses all of it.
- The story: ECHO was torn into shards when NULL vanished, and the Static
  seeps into the void she left. ECHO's briefings start as broken noise and
  grow clearer with every shard; the Static speaks in red, the Reaper
  watches in grey. The prologue, the briefings and the ending with ECHO
  whole again.
- NIRUX from the canon, drawn small from the side at the size of a tile
  (`hero::tiny`), with digging, walking, pushing and cheering poses. The
  scarf is the life: every life lost burns a piece of it.
- The chamber editor: new chambers of any size from 12x8 to 100x60 or
  copies of the built-in ones, painting with the keyboard, the mouse or a
  pad, every header field, a check, trying a chamber out straight from the
  editor, saving to `~/.local/share/nirux-iii/chambers/`, and "Your
  chambers" in the main menu to play them. The chamber format is
  documented in the README.
- Easy, Normal and Hard (bits, time and how fast the creatures move),
  chamber select, pause with restart, scores and high scores, the attract
  mode playing recorded chambers.
- Twelve new songs on the SID-style synthesiser, with the hero's call in
  the title, the last chamber and the ending, and sound effects for
  digging, bits, landing blocks, explosions, bells, gates, pipes, the
  exit opening and the Static.
- Every built-in chamber has a recorded solution for each difficulty, and
  the tests replay them all and require the chamber cleared. More tests
  cover the physics rule by rule, the chamber format, the editor and a
  picture of every screen; an Xvfb test plays, pauses and builds a chamber
  with the keyboard and the mouse.
- The engine comes from NIRUX II: CPU scaling into MIT-SHM at any screen
  size (RENDER scaling stays opt-in), fullscreen or windowed, keyboard and
  gamepads, `--snap` pictures without a window, and `--version` for the
  installer.
