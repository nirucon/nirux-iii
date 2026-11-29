#!/bin/sh
# Record the solutions of the given built-in chambers (all when none are
# given) with the planner and write assets/solutions/NN.txt. A development
# tool: run from the repository root after `cargo build --release`.
set -eu
for n in ${@:-1 2 3 4 5 6 7 8 9 10}; do
    f=$(printf "assets/solutions/%02d.txt" "$n")
    out=$( { echo "# NIRUX III: recorded solutions for chamber $n, one line per difficulty."
        echo "# Each letter is one tick (U R D L move, u r d l take in place, . wait),"
        echo "# a number after it repeats it. Found with: nirux-iii --solve $n"
        ./target/release/nirux-iii --solve "$n"; } )
    lines=$(printf '%s\n' "$out" | grep -c '^[a-z]*: ' || true)
    if [ "$lines" -ne 3 ]; then echo "chamber $n: only $lines solutions" >&2; exit 1; fi
    printf '%s\n' "$out" > "$f"
    echo "chamber $n recorded"
done
