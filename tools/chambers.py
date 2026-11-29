#!/usr/bin/env python3
"""The ten built-in chambers of NIRUX III, written to assets/chambers/.
A development tool: run it from the repository root after changing a map,
then record the solutions again with `nirux-iii --solve N`."""
from ch import write

# 1: digging, bits, falling blocks.
write(1, """
name: THE SILENT BANK
quota: 6 8 9
time: 150 120 100
music: dig
look: rust
echo: ##.. N#.U# .. #.##..## ..##
echo: #..SH##DS.. ##..D##P.. ##
tip: DIG WITH THE ARROWS. TAKE THE BITS.
tip: BLOCKS FALL. NEVER STAND UNDER ONE.
""", [
"WWWWWWWWWWWWWWWWWWWW",
"WP.......o....*...oW",
"W..*.o......o...*..W",
"W....o..*......o...W",
"W.o.......##.......W",
"W...*..o..##..*..o.W",
"W..o.........o.....W",
"W.*.....*.o......*.W",
"W....o.......o.....W",
"W.o....*....*.....XW",
"WWWWWWWWWWWWWWWWWWWW",
])

# 2: rolling off blocks and walls, pushing, taking in place.
write(2, """
name: LOOSE MEMORY
quota: 10 13 15
time: 200 160 130
music: dig
look: rust
echo: N#RUX.. ##. ONE #HARD.. ##
echo: ##. NI#E MOR#.. ##. DEEP#R
tip: THINGS ROLL OFF BLOCKS AND WALLS.
tip: HOLD AGAINST A BLOCK TO PUSH IT.
""", [
"WWWWWWWWWWWWWWWWWWWWWWWWWW",
"WP......o.o.o......*.....W",
"W..*....*ooo*......#..o..W",
"W.......#####.....#*#..*.W",
"W...o.............#####..W",
"W..o*o....*...o..........W",
"W.#####.......o....*.....W",
"W.........o*o.........o..W",
"W..*......###.....o.o....W",
"W.....o........*..ooo..*.W",
"W.o...*..........#####...W",
"W....###...*..o.......*..W",
"W..*...........o.....oX..W",
"WWWWWWWWWWWWWWWWWWWWWWWWWW",
])

from ch import Map

# 3: orphans.
m = Map(32, 16, seed=3)
m.rect(10, 3, 12, 6, ' ')
m.rect(12, 4, 8, 4, '.')
m.put(12, 4, ["..*..*..", "########", "#**..**#", "########"])
m.put(15, 3, 'q')
m.put(16, 8, 'q')
m.put(14, 1, 'o')
m.put(17, 1, 'o')
m.rect(6, 11, 4, 3, ' ')
m.put(6, 12, "q **")
m.rect(22, 11, 4, 3, ' ')
m.put(22, 12, "** q")
m.scatter('*', 5, 1, 1, 9, 9)
m.scatter('*', 5, 22, 1, 30, 9)
m.scatter('*', 8, 1, 9, 30, 14)
m.scatter('o', 6, 1, 1, 9, 14)
m.scatter('o', 6, 22, 1, 30, 14)
m.scatter('o', 4, 10, 9, 21, 14)
m.put(1, 1, 'P')
m.put(28, 14, 'X')
write(3, """
name: THE ORPHANAGE
quota: 12 15 18
time: 240 190 160
music: fall
look: moss
echo: NIR#X. I AM IN ##N PIECES.
echo: ##. THE STATIC #ILLS THE #APS.
tip: ORPHANS EXPLODE NEXT TO YOU.
tip: DROP A BLOCK ON ONE: IT BLASTS WALLS.
""", m)

# 4: daemons in shafts: push the block in and the daemon is crushed.
m = Map(36, 18, seed=4)
for s in (8, 18, 28):
    r = 4
    for y in range(r, r + 7):
        m.put(s - 1, y, '#')
        m.put(s + 1, y, '#')
    m.rect(s, r, 1, 6, ' ')
    m.put(s, r + 6, '#')
    m.put(s, r + 3, 'd')
    m.put(s - 1, r, 'o')
    m.put(s + 1, r, '#')

m.scatter('*', 14, 1, 1, 34, 16)
m.scatter('o', 16, 1, 1, 34, 16)
m.put(1, 1, 'P')
m.put(33, 15, 'X')
write(4, """
name: DAEMON VAULT
quota: 12 20 28
time: 260 210 180
music: fall
look: slate
echo: THE DAEMONS ##ARD MY SH#RDS.
echo: CRUSH THEM. TAKE ME BA#K.
tip: A CRUSHED DAEMON LEAVES NINE BITS.
tip: PUSH THE BLOCK INTO THE SHAFT.
""", m)

# 5: the Static, held in by a row of bits.
m = Map(40, 20, seed=5)
m.rect(27, 1, 1, 8, 'W')
m.rect(28, 1, 11, 7, '.')
m.rect(28, 7, 11, 1, '*')
m.put(32, 3, 's')
m.scatter('*', 22, 1, 1, 26, 18)
m.scatter('*', 6, 27, 9, 38, 18)
m.scatter('o', 18, 1, 1, 26, 18)
m.scatter('o', 5, 27, 9, 38, 18)
m.rect(4, 14, 8, 1, ' ')
m.put(8, 14, 'q')
m.put(1, 1, 'P')
m.put(37, 17, 'X')
write(5, """
name: WHERE THE NOISE BEGINS
quota: 30 40 48
time: 300 240 200
music: echoes
look: ember
echo: THE STATIC IS H#RE. IN ME.
echo: SHUT IT IN AND IT ##LL BREAK.
static: WE ARE THE NOISE OUTSIDE.
static: WE FILL WHAT IS EMPTY.
tip: SHUT THE STATIC IN: IT TURNS TO BITS.
tip: LET IT GROW TOO BIG: DEAD BLOCKS.
static_max: 90
static_fast: 30
""", m)

# 6: the transcoder: blocks that fall through come out as bits.
m = Map(44, 22, seed=6)
m.rect(8, 12, 28, 1, 't')
m.rect(8, 13, 28, 3, ' ')
m.rect(7, 16, 30, 1, '#')
m.rect(7, 12, 1, 5, '#')
m.rect(36, 12, 1, 5, '#')
m.put(7, 14, '.')
m.put(7, 15, '.')
m.rect(8, 10, 28, 1, 'o')
m.scatter('o', 30, 8, 3, 35, 9)
m.scatter('*', 4, 1, 1, 42, 9)
m.scatter('*', 6, 1, 17, 42, 20)
m.scatter('o', 8, 1, 17, 42, 20)
m.put(1, 1, 'P')
m.put(41, 20, 'X')
write(6, """
name: THE TRANSCODER
quota: 16 22 28
time: 300 240 200
music: echoes
look: ash
echo: A TRANSCODER. OLD CORE #ORK.
echo: WHAT FALLS THROUGH IS REMADE.
reaper: THESE CHAMBERS ARE NOT MINE.
reaper: BUT I WATCH THEM.
tip: WAKE IT WITH A FALLING BLOCK. IT
tip: TURNS WHAT FALLS THROUGH TO BITS.
transcode: 30
""", m)

# 7: dark banks joined by pipes.
m = Map(50, 24, seed=7)
m.rect(16, 1, 1, 22, 'W')
m.rect(33, 1, 1, 22, 'W')
m.put(16, 18, '1')
m.put(16, 4, '1')
m.put(33, 20, '2')
m.put(33, 4, '2')
m.rect(2, 10, 13, 1, ' ')
m.put(9, 10, 'q')
m.rect(20, 9, 10, 6, ' ')
m.rect(22, 10, 6, 4, '.')
m.put(22, 11, "*####*")
m.put(22, 12, "#****#")
m.put(24, 9, 'q')
m.rect(36, 8, 4, 3, ' ')
m.put(36, 9, "q *.")
m.rect(42, 14, 5, 3, ' ')
m.put(42, 15, "*  q ")
m.scatter('*', 9, 1, 1, 15, 21)
m.scatter('o', 9, 1, 1, 15, 21)
m.scatter('*', 8, 17, 1, 32, 21)
m.scatter('o', 9, 17, 1, 32, 21)
m.scatter('*', 10, 34, 1, 48, 21)
m.scatter('o', 9, 34, 1, 48, 21)
m.put(15, 18, '.')
m.put(17, 4, '.')
m.put(32, 20, '.')
m.put(34, 4, '.')
m.put(1, 1, 'P')
m.put(47, 21, 'X')
write(7, """
name: THE DARK BANKS
quota: 20 26 30
time: 330 270 230
music: dark
look: void
dark: yes
echo: THE BANKS ARE DARK. THE VISOR
echo: IS THE ONLY LIGHT LEFT TO YOU.
tip: PIPES IN THE BEDROCK CARRY YOU THROUGH.
tip: THE OPEN EXIT SHINES IN THE DARK.
""", m)

# 8: the cron hall: the bells swap the gates and wake the sleepers.
m = Map(56, 26, seed=8)
m.rect(14, 1, 1, 24, '=')
m.rect(28, 1, 1, 24, '_')
m.rect(42, 1, 1, 24, '=')
for x in (13, 15, 27, 29, 41, 43):
    m.put(x, 1, 'B')
m.rect(16, 12, 11, 1, ' ')
m.put(21, 12, 'D')
m.rect(30, 6, 11, 1, ' ')
m.put(35, 6, 'D')
m.rect(30, 18, 11, 1, ' ')
m.put(33, 18, 'D')
m.put(33, 17, 'o')
m.put(37, 5, 'o')
m.rect(44, 9, 10, 1, ' ')
m.put(50, 9, 'D')
m.rect(44, 16, 10, 1, ' ')
m.put(46, 16, 'Q')
m.scatter('*', 11, 1, 2, 12, 24)
m.scatter('o', 7, 1, 2, 12, 24)
m.scatter('*', 12, 16, 2, 26, 24)
m.scatter('o', 8, 16, 2, 26, 24)
m.scatter('*', 12, 30, 2, 40, 24)
m.scatter('o', 8, 30, 2, 40, 24)
m.scatter('*', 10, 44, 2, 54, 24)
m.scatter('o', 8, 44, 2, 54, 24)
m.put(1, 2, 'P')
m.put(53, 23, 'X')
write(8, """
name: THE CRON HALL
quota: 28 34 38
time: 260 220 190
music: bells
look: rust
bells: swap wake
bell_every: 15
echo: THE CRON BELLS STILL KEEP TIME
echo: DOWN HERE. LISTEN, AND WAIT.
static: SHE WILL NEVER BE WHOLE.
tip: THE BELLS SWAP THE GATES AND WAKE
tip: THE SLEEPERS. TWO TOLLS, THEN THE BELL.
""", m)

# 9: the fork garden: forks split, and the bell turns gravity over.
m = Map(64, 30, seed=9)
for (x, y, w, h, f) in ((4, 4, 14, 6, (9, 6)), (26, 14, 16, 6, (33, 16)), (46, 5, 13, 7, (52, 7))):
    m.rect(x, y, w, h, ' ')
    m.rect(x, y + h, w, 1, '#')
    m.rect(x, y - 1, w, 1, '#')
    m.put(f[0], f[1], 'f')
    for k in range(3):
        m.put(x + 2 + k * 4, y + h - 1, 'o')
m.rect(6, 22, 20, 1, '#')
m.rect(40, 24, 18, 1, '#')
m.scatter('*', 40, 1, 1, 62, 28)
m.scatter('o', 34, 1, 1, 62, 28)
m.put(1, 1, 'P')
m.put(61, 27, 'X')
write(9, """
name: THE FORK GARDEN
quota: 26 32 38
time: 380 320 270
music: bells
look: moss
bells: gravity
bell_every: 25
gravity_time: 3
fork_every: 7
fork_max: 14
echo: THE FORKS MULTIPLY. AND WHEN
echo: THE BELL RINGS, ALL FALLS UP.
reaper: I REAP WHAT IS DONE.
reaper: SHE IS NOT DONE. HURRY.
tip: FORKS SPLIT. CRUSHED, EACH LEAVES A BIT.
tip: AFTER THE BELL, GRAVITY TURNS OVER.
""", m)

# 10: the Static itself, and everything else.
m = Map(72, 36, seed=10)
# The heart of the Static, held by rows of bits.
m.rect(29, 12, 1, 10, 'W')
m.rect(42, 12, 1, 10, 'W')
m.rect(30, 12, 12, 1, '*')
m.rect(30, 21, 12, 1, '*')
m.rect(30, 13, 12, 8, '.')
m.put(33, 15, 's')
m.put(38, 18, 's')
# Two daemon shafts in the north.
for s in (12, 20):
    r = 3
    for y in range(r, r + 7):
        m.put(s - 1, y, '#')
        m.put(s + 1, y, '#')
    m.rect(s, r, 1, 6, ' ')
    m.put(s, r + 6, '#')
    m.put(s, r + 3, 'd')
    m.put(s - 1, r, 'o')
# The transcoder in the north east.
m.rect(50, 8, 16, 1, 't')
m.rect(50, 9, 16, 2, ' ')
m.rect(49, 11, 18, 1, '#')
m.rect(49, 8, 1, 4, '#')
m.rect(66, 8, 1, 4, '#')
m.put(49, 10, '.')
m.rect(50, 6, 16, 1, 'o')
# Gates on the way to the exit, and cron sleepers.
m.rect(46, 25, 1, 10, '=')
m.rect(56, 25, 1, 10, '_')
m.rect(47, 24, 9, 1, '#')
m.rect(57, 24, 14, 1, '#')
m.put(45, 24, 'B')
m.put(57, 23, 'B')
m.put(46, 24, '#')
m.put(56, 24, '#')
m.rect(48, 29, 7, 1, ' ')
m.put(51, 29, 'Q')
# A pipe through bedrock to the west, and the fork's cavern.
m.rect(8, 16, 1, 12, 'W')
m.put(8, 26, '1')
m.put(8, 18, '1')
m.put(7, 26, '.')
m.put(9, 18, '.')
m.rect(14, 26, 10, 5, ' ')
m.rect(14, 31, 10, 1, '#')
m.put(18, 28, 'f')
m.put(15, 30, 'o')
m.put(21, 30, 'o')
# Orphans in the east.
m.rect(52, 15, 14, 1, ' ')
m.put(58, 15, 'q')
m.scatter('*', 34, 1, 1, 70, 34)
m.scatter('o', 40, 1, 1, 70, 34)
m.put(1, 1, 'P')
m.put(68, 33, 'X')
write(10, """
name: THE STATIC ITSELF
quota: 60 75 84
time: 600 500 430
music: static
look: void
bells: swap wake
bell_every: 20
static_max: 130
static_fast: 40
transcode: 25
fork_every: 8
fork_max: 10
echo: THIS IS WHERE IT ENDS, NIRUX.
echo: BRING ME HOME.
static: COME. BECOME THE NOISE.
static: THERE WAS NEVER ANY SIGNAL.
tip: EVERYTHING YOU HAVE LEARNED.
tip: SHUT THE HEART IN. TAKE IT ALL.
""", m)
