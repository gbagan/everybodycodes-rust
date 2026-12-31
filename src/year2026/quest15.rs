use either::Either;

use challenge_utils::{graph::search::dijkstra_with_buckets_and_tabulate, grid::*};

#[derive(Clone)]
struct Tunnel {
    length: u64,
    sulphur: u64,
    above: bool,
    extremity1: u64,
    extremity2: u64,
    loop_e1: u64,
    loop_e2: u64,
}

impl Tunnel {
    fn reverse(&self) -> Self {
        Tunnel {
            length: self.length,
            sulphur: self.sulphur,
            above: self.above,
            extremity1: self.extremity2,
            extremity2: self.extremity1,
            loop_e1: self.loop_e2,
            loop_e2: self.loop_e1,
        }
    }
}

pub fn part1(input: &str) -> u64 {
    let (tunnels, end) = get_tunnels::<true>(input);
    let mask = (1 << tunnels.len()) - 1;
    let mut best = u64::MAX;
    min_path(&tunnels, end, 0, mask, 0, &mut best);
    best
}

const NB_BUCKETS: usize = 150;

pub fn part2(input: &str) -> u64 {
    solve(input, 2026, false)
}

pub fn part3(input: &str) -> u64 {
    solve(input, 202620262026, true)
}

fn solve(input: &str, required_sulphur: u64, exact: bool) -> u64 {
    let (tunnels, end) = get_tunnels::<false>(input);

    // self-loops
    let (idx, mut cycle_len, mut cycle_sulphur) =
        tunnels
            .iter()
            .enumerate()
            .map(|(i, t)| (i, t.length + t.extremity2 - t.extremity1, t.sulphur))
            .min_by(|t1, t2| (t2.2 * t1.1).cmp(&(t1.2 * t2.1)))
            .unwrap();

    let mut cycle = vec![idx];

    // cycles of length 2
    for (i, t1) in tunnels.iter().enumerate() {
        for t2 in tunnels.iter().skip(i+1) {
            if t1.extremity2 < t2.extremity2 {
                break;
            }
            let w1 = t1.extremity1.abs_diff(t2.extremity1) + t1.extremity2.abs_diff(t2.extremity2) + t1.length + t2.length; // + additional_cost;
            let w2 = t1.sulphur + t2.sulphur;
            if cycle_sulphur * w1 < cycle_len * w2 { // w1 / w2 < cycle_len / cycle_sulphur
                cycle_len = w1;
                cycle_sulphur = w2;
                cycle.clear();
                cycle.push(i);
                //cycle.push(j);
            } else if cycle_sulphur * w1 == cycle_len * w2 {
                cycle.push(i);
                //cycle.push(j);
            }
        }
    }
    
    let remaining = (5 * cycle_sulphur + 30).next_multiple_of(cycle_sulphur) + required_sulphur % cycle_sulphur; 
    let skipped_sulphur = required_sulphur - remaining;
    let skipped_len = skipped_sulphur * cycle_len / cycle_sulphur;

    skipped_len + dijkstra(&tunnels, end, remaining, &cycle, exact)
}

fn get_tunnels<const PART1: bool>(input: &str) -> (Vec<Tunnel>, u64) {
    let mut grid = Grid::parse(input);
    let width = grid.width();
    let start = (grid.height() / 2) * grid.width();
    let end = start + grid.width() - 1;
    let above_offsets = [0usize.wrapping_sub(width), 1, width];
    let below_offsets = [width, 1, 0usize.wrapping_sub(width)];
    let mut tunnels = Vec::new();

    for u in start+1..end {
        if grid[u] == b'.' && grid[u + width] != b'#' {
            for (i, offsets) in [above_offsets, below_offsets].into_iter().enumerate() {
                let mut current = u + offsets[0];
                let mut d = 0;
                let mut sulphur = 0;
                let mut length = 1;
                while start > current || current > end  {
                    if grid[current + offsets[d]] == b'#' {
                        d += 1;
                    } else {
                        sulphur += (grid[current] == b'@') as u64;
                        current += offsets[d];
                        length += 1;
                    }
                }
                grid[current] = b'=';
                let tunnel = Tunnel {
                    length,
                    sulphur,
                    extremity1: (u - start) as u64,
                    extremity2: (current - start) as u64,
                    above: i == 0,
                    loop_e1: 0,
                    loop_e2: 0,
                };
                if !PART1 || tunnel.sulphur > 0 {
                    tunnels.push(tunnel);
                }
            }
        }
    }
    if PART1 {
        return (tunnels, width as u64 - 1);
    }


    let mut tunnels2: Vec<_> = tunnels.iter().filter(|t| t.sulphur > 0).cloned().collect();
    
    let comeback = |ext: u64, tunnel: &Tunnel| {
        ext.abs_diff(tunnel.extremity1) + ext.abs_diff(tunnel.extremity2) + tunnel.length 
    };
    
    for tunnel in &mut tunnels2 {
        tunnel.loop_e1 = 
            tunnels
                .iter()
                .map(|tunnel2| comeback(tunnel.extremity1, tunnel2))
                .min()
                .unwrap();

        tunnel.loop_e2 = 
            tunnels
                .iter()
                .map(|tunnel2| comeback(tunnel.extremity2, tunnel2))
                .min()
                .unwrap();
    }

    (tunnels2, width as u64 - 1)
}

fn min_path(tunnels: &[Tunnel], end: u64, position: u64, mask: u64, dist: u64, best: &mut u64) {
    if dist + end - position >= *best {
        return;
    } else if mask == 0 {
        *best = dist + end - position;
        return;
    }

    for (i, tunnel) in tunnels.iter().enumerate() {
        if mask & 1 << i != 0 {
            let Tunnel { extremity1, extremity2, length, .. } = tunnel;
            min_path(tunnels, end, *extremity2, mask & !(1 << i), dist + position.abs_diff(*extremity1) + *length, best);
            min_path(tunnels, end, *extremity1, mask & !(1 << i), dist + position.abs_diff(*extremity2) + *length, best);
        }
    }
}

fn dijkstra(tunnels: &[Tunnel], end: u64, required_sulphur: u64, cycle: &[usize], exact: bool) -> u64 {
    let tunnels: Vec<_> = tunnels.iter().flat_map(|t| [t.clone(), t.reverse()]).collect();
    let mut in_cycle = vec![false; tunnels.len()];
    for &u in cycle {
        in_cycle[2*u] = true;
        in_cycle[2*u+1] = true;
    }
    let len = end + 1;
    let in_cycle = &in_cycle;

    let successors = |&(position, remaining, abv, through_cycle): &(u64, u64, bool, bool)| {
        if remaining == 0 && through_cycle {
            return Either::Left(std::iter::once(((end, 0, false, true), (end - position) as u16)))
        }
        Either::Right(
            tunnels
                .iter()
                .enumerate()
                .filter_map(move |(i, tunnel)| {
                    let Tunnel { extremity1, extremity2, length, sulphur, above, loop_e1, .. } = *tunnel;       
                    if exact && sulphur > remaining {
                        return None;
                    }
                    let additional_cost = if position == extremity1 && abv == above { loop_e1 } else { 0 };
                    let weight = (position.abs_diff(extremity1) + length + additional_cost) as u16;
                    let next_remaining = remaining.saturating_sub(sulphur);
                    let next_through_cycle = through_cycle || in_cycle[i];
                    Some(((extremity2, next_remaining, above, next_through_cycle), weight))
                })
        )
    };
    
    dijkstra_with_buckets_and_tabulate::<NB_BUCKETS, _, _, _>(
        (4 * (required_sulphur + 1) * len) as usize,
        |&(pos, remaining, above, through_cycle)| 
            (4 * len * remaining + 4 * pos) as usize + 2 * above as usize + through_cycle as usize,
        (0, required_sulphur, false, false),
        |&(pos, ..)| pos == end,
        successors
    ).unwrap() as u64
}














/*
fn dijkstra(tunnels: &[Tunnel], end: u64, required_sulphur: u64, cycle: &[usize], exact: bool) -> u64 {
    let tunnels: Vec<_> = tunnels.iter().flat_map(|t| [t.clone(), t.reverse()]).collect();
    
    let mut in_cycle = vec![false; tunnels.len()];
    for &u in cycle {
        in_cycle[2*u] = true;
        in_cycle[2*u+1] = true;
    }



    let len = end + 1;
    let mut seen = vec![u16::MAX; (4 * (required_sulphur + 1) * len) as usize];

    let mut buckets: [Vec<_>; NB_BUCKETS] = std::array::from_fn(|_| Vec::new());
    buckets[0].push((0, 0, required_sulphur, false, false));

    let index_of = |pos: u64, remaining: u64, above: bool, through_cycle: bool| {
        (4 * len * remaining + 4 * pos) as usize + 2 * above as usize + through_cycle as usize
    };

    for index in 0.. {
        while let Some((position, dist, remaining, abv, through_cycle)) = buckets[index % NB_BUCKETS].pop() {
            if position == end {
                return dist;
            }

            if remaining == 0 && through_cycle {
                let new_dist = dist + end - position;
                buckets[new_dist as usize % NB_BUCKETS].push((end, new_dist, 0, false, true));
                continue;
            }

            for (i, tunnel) in tunnels.iter().enumerate() {
                let Tunnel { extremity1, extremity2, length, sulphur, above, loop_e1, loop_e2 } = *tunnel;
                if exact && sulphur > remaining {
                    continue;
                }
                let next_remaining = remaining.saturating_sub(sulphur);
                let next_through_cycle = through_cycle || in_cycle[i];
                let additional_cost = if position == extremity1 && abv == above { loop_e1 } else { 0 };
                let seen_dist = &mut seen[index_of(extremity2, next_remaining, above, next_through_cycle)];
                let next_dist = dist + position.abs_diff(extremity1) + length + additional_cost;
                if (next_dist as u16) < *seen_dist {
                    *seen_dist = next_dist as u16;
                    buckets[next_dist as usize % NB_BUCKETS].push((extremity2, next_dist, next_remaining, above, next_through_cycle));
                }
            }
        }
    }
    unreachable!()
}
*/

/* 
#[derive(Clone)]
struct Edge {
    from: usize,
    to: usize,
    w1: u64,
    w2: u64
}

impl Edge {
    fn new(from: usize, to: usize, w1: u64, w2: u64) -> Self {
        Self { from, to, w1, w2 }
    } 
}

// bellman-ford
fn negative_cycle(n: usize, edges: &[Edge], costs: &[i64]) -> Option<Vec<usize>> {
    let mut dist = vec![0; n];
    let mut pred = vec![usize::MAX; n];
    let mut last = usize::MAX;
    for _ in 0..n {
        last = usize::MAX;
        for (i, &Edge {from, to, ..}) in edges.iter().enumerate() {
            if dist[from] + costs[i] < dist[to] {
                dist[to] = dist[from] + costs[i];
                pred[to] = i;
                last = to;
            }
        }
        if last == usize::MAX {
            return None
        }
    }
    let mut x = last;
    for _ in 0..n {
        x = edges[pred[x]].from;
    }
    let mut y = x;
    let mut cycle = Vec::new();
    loop {
        cycle.push(pred[y]);
        y = edges[pred[y]].from;
        if y == x {
            cycle.reverse();
            return Some(cycle)
        }
    }
}

// Dinkelbach method

fn minimum_ratio_cycle(n: usize, edges: &[Edge]) -> Option<(u64, u64, Vec<usize>)> { 
    let mut costs = vec![-1; edges.len()];  
    
    //let c = edges.iter().enumerate().filter(|(_, e)| e.from == e.to).min_by_key(|(_, e)| Frac::new(e.w2 as i64, e.w1 as i64)).unwrap().0;
    //let mut cycle = vec![c];
    
    let mut cycle = negative_cycle(n, edges, &costs)?;
    loop {
        let p = cycle.iter().map(|&i| edges[i].w1).sum::<u64>();
        let q = cycle.iter().map(|&i| edges[i].w2).sum::<u64>();

        for (cost, e) in costs.iter_mut().zip(edges) {
            *cost = (e.w1  * q) as i64 - (e.w2 * p) as i64;
        }
        let Some(cycle2) = negative_cycle(n, edges, &costs)
            else { 
                return Some((p as u64, q as u64, cycle)) };
        cycle = cycle2;
    }
}
*/