#!/bin/sh
# Write the README's screenshots to docs/screenshots (a development tool;
# needs python3 with Pillow). Run from the repository root after
# `cargo build --release`.
set -eu
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
shot() {
    ./target/release/nirux-iii --snap "$2" "$3" "$T/$1.ppm"
    python3 - "$T/$1.ppm" "docs/screenshots/$1.png" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).resize((320, 200), Image.NEAREST).resize((960, 600), Image.NEAREST)
# An exact palette of the colours used (never more than the C64's 16 and
# the theme's 3), so nothing is merged.
cols = [c for _, c in im.getcolors(256)]
pal = Image.new("P", (1, 1))
pal.putpalette([v for c in cols for v in c] + [0] * (768 - 3 * len(cols)))
im.quantize(palette=pal, dither=Image.Dither.NONE).save(sys.argv[2], optimize=True)
PY
}
mkdir -p docs/screenshots
shot title title 150
shot story story2 420
shot briefing brief5 420
shot chamber1 chamber1 200
shot chamber3 chamber3 330
shot chamber5 chamber5 1900
shot chamber6 chamber6 270
shot dark chamber7 330
shot bells chamber8 960
shot chamber10 chamber10 2100
shot editor editor 30
shot editor-props editor-props 30
shot clear clear 200
shot ending ending 760
ls -l docs/screenshots
