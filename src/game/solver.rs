//! Finding and checking solutions. `replay` plays recorded commands on a
//! chamber and says whether it was cleared; the tests use it to prove that
//! every built-in chamber can be solved on every difficulty.
//!
//! `solve` is the planner that found those recordings (`nirux-iii --solve
//! N`): it walks to the nearest bit along a path through the current grid,
//! checks every step a few ticks ahead so nothing falls on NIRUX or blows
//! up next to it, and backs up to try another bit when it gets stuck. It
//! is a tool for making chambers, not part of the game.
use super::chamber::Chamber;
use super::sim::{Cmd, Sim, DX, DY, FALL, K, SLEEP};
use crate::config::Difficulty;
use std::collections::VecDeque;

/// A rectangle of cells, x0, y0, x1, y1 inclusive.
type Rect = (i32, i32, i32, i32);

/// Play `cmds` from the start; the state at the end and whether the
/// chamber was cleared with NIRUX alive.
pub fn replay(ch: &Chamber, d: Difficulty, cmds: &[Cmd]) -> (Sim, bool) {
    let mut s = Sim::new(ch, d);
    for &c in cmds {
        if s.done || !s.alive {
            break;
        }
        s.step(c);
    }
    let ok = s.done && s.alive;
    (s, ok)
}

fn enemy_near(s: &Sim, x: i32, y: i32) -> bool {
    (0..4).any(|d| {
        let c = s.get(x + DX[d], y + DY[d]);
        matches!(c.k, K::Orphan | K::Daemon | K::Fork) && c.f & SLEEP == 0
    })
}

/// Cells NIRUX can step on, and what each costs. Blocks that can be pushed
/// sideways count, at a price.
fn cost(s: &Sim, x: i32, y: i32, d: usize, target: (i32, i32), avoid: &[Rect]) -> Option<u32> {
    if avoid
        .iter()
        .any(|a| x >= a.0 && y >= a.1 && x <= a.2 && y <= a.3)
    {
        return None;
    }
    let c = s.get(x, y);
    let base = match c.k {
        K::Empty | K::Bit => 1,
        K::Dirt => 2,
        K::Exit if s.exit_open && (x, y) == target => 1,
        K::Block if (d == 1 || d == 3) && c.f & FALL == 0 => {
            let (bx, by) = (x + DX[d], y);
            let under = s.kind(x, y + s.gravity);
            if s.kind(bx, by) == K::Empty && under != K::Empty {
                6
            } else {
                return None;
            }
        }
        _ => return None,
    };
    // Keep away from enemies and from under falling things.
    let mut extra = 0;
    if enemy_near(s, x, y) {
        extra += 40;
    }
    let above = s.get(x, y - s.gravity);
    if matches!(above.k, K::Block | K::Bit) {
        extra += if above.f & FALL != 0 { 30 } else { 2 };
    }
    Some(base + extra)
}

/// The first step from NIRUX towards `target` on the cheapest path, and
/// the path's cost. Dijkstra on a small grid with a bucket queue.
fn first_step(s: &Sim, target: (i32, i32), avoid: &[Rect]) -> Option<(u8, u32)> {
    let (w, h) = (s.w, s.h);
    let n = (w * h) as usize;
    let mut dist = vec![u32::MAX; n];
    let mut first = vec![255u8; n];
    let start = (s.py * w + s.px) as usize;
    dist[start] = 0;
    let mut q: VecDeque<(u32, usize)> = VecDeque::new();
    q.push_back((0, start));
    // A simple label-correcting search; the grids are small.
    while let Some((dd, i)) = q.pop_front() {
        if dd > dist[i] {
            continue;
        }
        let (x, y) = ((i as i32) % w, (i as i32) / w);
        if (x, y) == target {
            continue;
        }
        for d in 0..4 {
            let (nx, ny) = (x + DX[d], y + DY[d]);
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                continue;
            }
            // Pipes: stepping into one comes out past the other end.
            let (ex, ey) = if s.kind(nx, ny) == K::Pipe {
                match pipe_out(s, nx, ny, d) {
                    Some(p) => p,
                    None => continue,
                }
            } else {
                (nx, ny)
            };
            let Some(c) = cost(s, ex, ey, d, target, avoid) else {
                continue;
            };
            let j = (ey * w + ex) as usize;
            let nd = dd + c;
            if nd < dist[j] {
                dist[j] = nd;
                first[j] = if i == start { d as u8 } else { first[i] };
                q.push_back((nd, j));
            }
        }
    }
    let t = (target.1 * w + target.0) as usize;
    (dist[t] != u32::MAX && t != start).then(|| (first[t], dist[t]))
}

fn pipe_out(s: &Sim, x: i32, y: i32, d: usize) -> Option<(i32, i32)> {
    let i = s.idx(x, y)?;
    let &(_, a, b) = s.pipe_to.iter().find(|p| p.1 == i || p.2 == i)?;
    let j = if a == i { b } else { a } as i32;
    Some((j % s.w + DX[d], j / s.w + DY[d]))
}

/// Whether NIRUX can live through the next few ticks from here, doing one
/// thing steadily (standing, or walking one way).
fn safe(s: &Sim, depth: u32) -> bool {
    if !s.alive {
        return false;
    }
    if s.done {
        return true;
    }
    let tries = [Cmd::NONE, Cmd::go(0), Cmd::go(1), Cmd::go(2), Cmd::go(3)];
    tries.iter().any(|&c| {
        let mut t = s.clone();
        for _ in 0..depth {
            t.step(c);
            if !t.alive {
                return false;
            }
        }
        true
    })
}

struct Search {
    /// Rectangles the planner keeps out of (x0, y0, x1, y1).
    avoid: Vec<Rect>,
    budget: u64,
    best: u32,
    verbose: bool,
}

/// Walk to `target` (or to any bit, which counts as reaching it). Returns
/// the commands and the state after, or None when stuck or lost.
fn walk(s: &Sim, target: (i32, i32), exit: bool, sr: &mut Search) -> Option<(Sim, Vec<Cmd>)> {
    let mut s = s.clone();
    let got0 = s.got;
    let mut out = Vec::new();
    let mut waited = 0;
    let limit = (s.w + s.h) as usize * 6 + 200;
    while out.len() < limit {
        if sr.budget == 0 {
            return None;
        }
        sr.budget -= 1;
        if exit && s.done {
            return Some((s, out));
        }
        if !exit && s.got > got0 {
            return Some((s, out));
        }
        let step = first_step(&s, target, &sr.avoid);
        let mut order: Vec<Cmd> = Vec::new();
        match step {
            Some((d, _)) => {
                order.push(Cmd::go(d));
                order.push(Cmd::NONE);
            }
            None => {
                waited += 1;
                if waited > 120 {
                    return None;
                }
                order.push(Cmd::NONE);
            }
        }
        for d in 0..4 {
            if !order.contains(&Cmd::go(d)) {
                order.push(Cmd::go(d));
            }
        }
        let mut moved = false;
        for c in order {
            let mut t = s.clone();
            t.step(c);
            if safe(&t, 3) {
                s = t;
                out.push(c);
                moved = true;
                break;
            }
        }
        if !moved {
            return None;
        }
    }
    None
}

/// Every bit, nearest first by path cost.
fn targets(s: &Sim, avoid: &[Rect]) -> Vec<(i32, i32)> {
    let mut v: Vec<((i32, i32), u32)> = Vec::new();
    for y in 0..s.h {
        for x in 0..s.w {
            if s.kind(x, y) == K::Bit {
                if let Some((_, c)) = first_step(s, (x, y), avoid) {
                    v.push(((x, y), c));
                }
            }
        }
    }
    v.sort_by_key(|t| t.1);
    v.into_iter().map(|t| t.0).collect()
}

fn exit_pos(s: &Sim) -> Option<(i32, i32)> {
    (0..s.w * s.h)
        .find(|&i| s.c[i as usize].k == K::Exit)
        .map(|i| (i % s.w, i / s.w))
}

fn dfs(s: &Sim, cmds: &mut Vec<Cmd>, sr: &mut Search, width: usize) -> bool {
    if s.done && s.alive {
        return true;
    }
    if sr.budget == 0 {
        return false;
    }
    let exit = s.got >= s.rules.quota;
    let goals: Vec<(i32, i32)> = if exit {
        exit_pos(s).into_iter().collect()
    } else {
        let t = targets(s, &sr.avoid);
        if t.is_empty() {
            // Nothing in reach: wait for the world to change (a bell, the
            // Static closing in) if that is safe.
            let mut w = s.clone();
            let mut waited = Vec::new();
            for _ in 0..40 {
                w.step(Cmd::NONE);
                waited.push(Cmd::NONE);
                if !w.alive {
                    return false;
                }
            }
            if targets(&w, &sr.avoid).is_empty() && w.time_left < s.time_left.saturating_sub(300) {
                return false;
            }
            let n = cmds.len();
            cmds.extend(waited);
            if dfs(&w, cmds, sr, width) {
                return true;
            }
            cmds.truncate(n);
            return false;
        }
        t.into_iter().take(width).collect()
    };
    for g in goals {
        if let Some((next, part)) = walk(s, g, exit, sr) {
            let n = cmds.len();
            cmds.extend(part);
            if next.got > sr.best {
                sr.best = next.got;
                if sr.verbose {
                    eprintln!(
                        "  {} of {} at tick {}, {} s left",
                        next.got,
                        next.rules.quota,
                        next.tick,
                        next.seconds_left()
                    );
                }
            }
            if dfs(&next, cmds, sr, width) {
                return true;
            }
            cmds.truncate(n);
        }
    }
    false
}

/// Walk until NIRUX stands on (x, y).
fn goto(s: &Sim, target: (i32, i32), sr: &mut Search) -> Option<(Sim, Vec<Cmd>)> {
    let mut s = s.clone();
    let mut out = Vec::new();
    for _ in 0..2000 {
        if (s.px, s.py) == target {
            return Some((s, out));
        }
        let (d, _) = first_step(&s, target, &sr.avoid)?;
        let mut done = false;
        for c in [Cmd::go(d), Cmd::NONE] {
            let mut t = s.clone();
            t.step(c);
            if safe(&t, 3) {
                s = t;
                out.push(c);
                done = true;
                break;
            }
        }
        if !done {
            return None;
        }
        sr.budget = sr.budget.saturating_sub(1);
    }
    None
}

/// A route given by hand for the parts the planner would not think of
/// (crushing a daemon, feeding the transcoder): one step a line, `go X Y`,
/// `wait N`, `waitfor X Y` (until an enemy is there), `bits N` (plan until
/// N are taken), `cmds R4D2` (raw commands). The planner does the rest.
pub fn follow_route(
    ch: &Chamber,
    d: Difficulty,
    route: &str,
    verbose: bool,
) -> Result<(Sim, Vec<Cmd>, Vec<Rect>), String> {
    let mut s = Sim::new(ch, d);
    let mut cmds = Vec::new();
    let mut sr = Search {
        avoid: Vec::new(),
        budget: 2_000_000,
        best: 0,
        verbose,
    };
    for (n, line) in route.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let w: Vec<&str> = l.split_whitespace().collect();
        let num = |i: usize| w.get(i).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
        let fail = |what: &str, s: &Sim| {
            format!(
                "route line {}: {what} failed at tick {} ({},{}) alive {}",
                n + 1,
                s.tick,
                s.px,
                s.py,
                s.alive
            )
        };
        match w[0] {
            "go" => {
                let (ns, part) = goto(&s, (num(1), num(2)), &mut sr).ok_or(fail(l, &s))?;
                s = ns;
                cmds.extend(part);
            }
            "wait" => {
                for _ in 0..num(1) {
                    s.step(Cmd::NONE);
                    cmds.push(Cmd::NONE);
                }
            }
            "waitfor" => {
                let (x, y) = (num(1), num(2));
                let mut k = 0;
                while !matches!(s.kind(x, y), K::Orphan | K::Daemon | K::Fork) {
                    s.step(Cmd::NONE);
                    cmds.push(Cmd::NONE);
                    k += 1;
                    if k > 900 || !s.alive {
                        return Err(fail(l, &s));
                    }
                }
            }
            "push" => {
                let d = num(1) as u8;
                let (x0, y0) = (s.px, s.py);
                let mut k = 0;
                while (s.px, s.py) == (x0, y0) {
                    s.step(Cmd::go(d));
                    cmds.push(Cmd::go(d));
                    k += 1;
                    if k > 30 || !s.alive {
                        return Err(fail(l, &s));
                    }
                }
            }
            "waitopen" => {
                let (x, y) = (num(1), num(2));
                let mut k = 0;
                while s.kind(x, y) == K::Gate {
                    s.step(Cmd::NONE);
                    cmds.push(Cmd::NONE);
                    k += 1;
                    if k > 900 || !s.alive {
                        return Err(fail(l, &s));
                    }
                }
            }
            "waitquiet" => {
                let mut k = 0;
                while s.static_count > 0 {
                    s.step(Cmd::NONE);
                    cmds.push(Cmd::NONE);
                    k += 1;
                    if k > 3000 || !s.alive {
                        return Err(fail(l, &s));
                    }
                }
            }
            "cmds" => {
                for c in super::sim::decode(w.get(1).copied().unwrap_or("")) {
                    s.step(c);
                    cmds.push(c);
                }
            }
            "bits" => {
                let want = num(1) as u32;
                while s.got < want {
                    let t = targets(&s, &sr.avoid);
                    let mut ok = false;
                    for g in t.into_iter().take(3) {
                        if let Some((ns, part)) = walk(&s, g, false, &mut sr) {
                            s = ns;
                            cmds.extend(part);
                            ok = true;
                            break;
                        }
                    }
                    if !ok {
                        return Err(fail(l, &s));
                    }
                }
            }
            "avoid" => sr.avoid.push((num(1), num(2), num(3), num(4))),
            "clear" => sr.avoid.clear(),
            other => return Err(format!("route line {}: unknown step {other}", n + 1)),
        }
        if !s.alive {
            return Err(fail(l, &s));
        }
        if verbose {
            eprintln!(
                "  route {}: tick {} at ({},{}) got {}",
                l, s.tick, s.px, s.py, s.got
            );
        }
    }
    Ok((s, cmds, sr.avoid))
}

/// Search for a solution, after an optional hand-made route. `budget`
/// bounds the work (ticks simulated in walks).
/// The grid as text, for looking at a plan.
pub fn picture(s: &Sim) -> String {
    let mut out = String::new();
    for y in 0..s.h {
        for x in 0..s.w {
            out.push(match s.kind(x, y) {
                K::Empty => ' ',
                K::Dirt => '.',
                K::Steel => 'W',
                K::Brick => '#',
                K::Block => 'o',
                K::Bit => '*',
                K::Exit => 'X',
                K::Player => 'P',
                K::Orphan => 'q',
                K::Daemon => 'd',
                K::Fork => 'f',
                K::Static => 's',
                K::Trans => 't',
                K::Gate => '=',
                K::Pipe => '1',
                K::Bell => 'B',
                K::Boom => '%',
            });
        }
        out.push('\n');
    }
    out
}

pub fn solve(
    ch: &Chamber,
    d: Difficulty,
    route: &str,
    budget: u64,
    verbose: bool,
) -> Option<Vec<Cmd>> {
    let (start, pre, avoid) = match follow_route(ch, d, route, verbose) {
        Ok(r) => r,
        Err(e) => {
            if verbose {
                eprintln!("  {e}");
            }
            return None;
        }
    };
    for width in [1, 2, 3] {
        let s = start.clone();
        let mut sr = Search {
            avoid: avoid.clone(),
            budget,
            best: 0,
            verbose,
        };
        let mut cmds = pre.clone();
        if dfs(&s, &mut cmds, &mut sr, width) {
            return Some(cmds);
        }
        if verbose {
            eprintln!("  width {width}: no solution, best {} bits", sr.best);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::super::chamber::{builtin, solution};
    use super::*;

    #[test]
    fn every_chamber_is_cleared_by_its_recorded_solution_on_every_difficulty() {
        for n in 0..10 {
            let c = builtin(n);
            for d in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
                let cmds = solution(n, d);
                assert!(!cmds.is_empty(), "chamber {} {:?}: no solution", n + 1, d);
                let (s, ok) = replay(&c, d, &cmds);
                assert!(
                    ok,
                    "chamber {} {:?}: not cleared (alive {}, {} of {} bits, tick {})\n{}",
                    n + 1,
                    d,
                    s.alive,
                    s.got,
                    s.rules.quota,
                    s.tick,
                    picture(&s)
                );
                assert!(s.got >= s.rules.quota);
            }
        }
    }

    #[test]
    fn a_wrong_solution_does_not_clear() {
        let c = builtin(0);
        let (_, ok) = replay(&c, Difficulty::Normal, &super::super::sim::decode("R10"));
        assert!(!ok);
    }

    #[test]
    fn the_planner_solves_a_small_chamber() {
        let c = builtin(0);
        let cmds = solve(&c, Difficulty::Normal, "", 200_000, false).expect("a plan");
        assert!(replay(&c, Difficulty::Normal, &cmds).1);
    }
}
