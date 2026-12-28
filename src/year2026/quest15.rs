use std::collections::VecDeque;

use crate::util::{grid::*, frac::*, heap::MinHeap};

const WALL: u16 = u16::MAX;
const EMPTY: u16 = u16::MAX-1;
const EAST: usize = 0;
//const SOUTH: usize = 1;
//const WEST: usize = 2;
//const NORTH: usize = 3;
const START: usize = 0;
const END: usize = 1;

type Graph = Vec<Vec<usize>>;
type WeightedGraph = Vec<Vec<(usize, u32)>>;

struct Compacted {
    graph: WeightedGraph,
    tile_index: Vec<usize>,
    nb_tiles: usize
}


pub fn part1(input: &str) -> u32 {
    let grid = Grid::parse(input);
    let compacted = build_compacted(&grid);

    let mut best = u32::MAX; 
    let missing_tiles = ((1 << compacted.nb_tiles) - 1) & !(1 << START);
    min_path(&compacted, START, missing_tiles, 0, &mut best);
    best
}

pub fn part2(input: &str) -> u64 {
    solve(input, 2026)
}

pub fn part3(input: &str) -> u64 {
    solve(input, 202620262026)
}

pub fn solve(input: &str, v: u64) -> u64 {
    let grid = Grid::parse(input);
    let Compacted { graph, tile_index: _, nb_tiles } = build_compacted(&grid);
    let len = graph.len();

    let vertices: Vec<_> = (2..graph.len()).collect();
    let result = minimum_mean_cycle(&graph, &vertices);

    let cycle_len = result.vertices.len() as u64;
    //println!("{} {} {}", cycle_len, result.mean.num(), result.mean.denom());
    //assert!((result.mean.num() * cycle_len as i64) % result.mean.denom() == 0);
    let remaining = (3 * nb_tiles as u64).next_multiple_of(cycle_len) + v % cycle_len;
    // let remaining = 2 * cycle_len + v % cycle_len; 
    let skipped_len = v - remaining;
    let skipped_weight = skipped_len * result.mean.num() as u64 / result.mean.denom() as u64;

    let mut in_cycle = vec![false; len];
    for v in vertices {
        in_cycle[v] = true;
    }

    let mut seen = vec![u32::MAX; 2 * (remaining as usize + 2) * len];
    let mut heap = MinHeap::with_capacity(1024);
    heap.push(0, (START, remaining as u32 + 1, false));  // +1 because E is not a sulphur

    let index = |pos: usize, sulphur: u32, cycle: bool| {
        2 * len * sulphur as usize + 2 * pos + cycle as usize
    };

    // dijkstra
    while let Some((dist, (position, sulphur, cycle))) = heap.pop() {
        if position == END && sulphur == 0 && cycle {
            return skipped_weight + dist as u64;
        }
        for &(next_pos, weight) in &graph[position] {
            let next_sulphur = sulphur.saturating_sub(1);
            let next_cycle = cycle || in_cycle[next_pos];
            let seen_dist = &mut seen[index(next_pos, next_sulphur, next_cycle)];
            let next_dist = dist + weight;
            if next_dist < *seen_dist {
                *seen_dist = next_dist;
                heap.push(next_dist, (next_pos, next_sulphur, next_cycle));
            }
        }
    }
    unreachable!()
}

fn build_compacted(grid: &Grid<u8>) -> Compacted {
    let offsets = grid.offsets();
    let mut tiles = vec![0, 0]; // start, end and sulphur
    let mut idx = 0;
    let grid = grid.map(|tile| {
        let c =match *tile {
            b'#' => WALL,
            b'S' => { tiles[START] = idx; START as u16  },
            b'E' => { tiles[END] = idx; END as u16 },
            b'@' => { tiles.push(idx); tiles.len() as u16 - 1 },
            _ => EMPTY,
        };
        idx += 1;
        c
    });

    let mut index_of = vec![[usize::MAX; 4]; tiles.len()];
    let mut tile_index = vec![START, END];
    index_of[START][EAST] = START;
    index_of[END][EAST] = END;
    let mut ii = 2;
    for i in 2..tiles.len() {
        for (dir, &offset) in offsets.iter().enumerate() {
            if grid[tiles[i] + offset] != WALL {
                index_of[i][dir] = ii;
                tile_index.push(i);
                ii += 1;
            }
        }
    }
    

    let len = ii;
    let mut graph = vec![vec!(); len];
    let mut seen = vec![false; grid.len()];
    let mut queue = VecDeque::new();
    bfs(&grid, &mut queue, &mut graph[START], &index_of, &mut seen, tiles[START], EAST);
    for start in 2..tiles.len() {
        for dir in 0..4 {
            let index = index_of[start][dir];
            if index != usize::MAX {
                bfs(&grid, &mut queue, &mut graph[index], &index_of, &mut seen, tiles[start], dir);
            }
        }
    }

    Compacted { graph, tile_index, nb_tiles: tiles.len() }
}

fn bfs(
    grid: &Grid<u16>,
    queue: &mut VecDeque<(usize, usize, u32)>,
    adj: &mut Vec<(usize, u32)>,
    index_of: &[[usize; 4]],
    seen: &mut [bool],
    start: usize,
    direction: usize
) {
    let offsets = grid.offsets();
    seen.fill(false);
    queue.clear();
    queue.push_back((start+offsets[direction], direction, 1));
    while let Some((current, dir, dist)) = queue.pop_front() {
        match grid[current] {
            c if c == START as u16 => continue,
            c if c == END as u16 => {
                adj.push((END, dist));
                continue;
            },
            c if c < EMPTY => {
                for other_dir in 0..4 {
                    if other_dir != dir ^ 2 && grid[current + offsets[other_dir]] != WALL {
                        adj.push((index_of[c as usize][other_dir], dist));
                    }
                }
                continue;
            }
            _ => {},
        }
        for (next_dir, &offset) in offsets.iter().enumerate() {
            if next_dir == dir ^ 2 {
                continue;
            }
            let next = current + offset;
            if seen[next] || grid[next] == WALL {
                continue;
            } else if grid[next] == EMPTY {
                seen[next] = true;
            }
            queue.push_back((next, next_dir, dist + 1));
        }
    }
}

fn min_path(compacted: &Compacted, position: usize, missing_tiles: u64, dist: u32, best: &mut u32) {
    let Compacted { graph, tile_index, nb_tiles: _ } = compacted;
    if dist >= *best {
        return;
    }
    
    if missing_tiles == 0 {
        *best = dist;
        return;
    }
    if position == END { // we reach the exit with missing tiles
        return;
    }

    for &(next_pos, weight) in &graph[position] {
        let tile = tile_index[next_pos];
        if missing_tiles & 1 << tile != 0 {
            min_path(
                compacted,
                next_pos,
                missing_tiles & !(1 << tile),
                dist + weight,
                best
            );
        }
    }

}

struct MinimumMeanCycle {
    mean: Frac,
    vertices: Vec<usize>,
}

fn karp(graph: &WeightedGraph, vertices: &[usize]) -> Frac {
    const INF: i64 = i64::MAX / 4;
    
    let n = vertices.len();
    let mut local = vec![usize::MAX; graph.len()];

    for (i, &v) in vertices.iter().enumerate() {
        local[v] = i;
    }

    //let mut dp = vec![vec![INF; n]; n + 1];
    let mut dp = vec![INF; n * (n+1)];
    dp[0] = 0;

    for k in 1..=n {
        for (u_idx, &u) in vertices.iter().enumerate() {
            if dp[ n *(k - 1) + u_idx] == INF {
                continue;
            }

            for &(v, w) in &graph[u] {
                let v_idx = local[v];

                if v_idx == usize::MAX {
                    continue;
                }

                let candidate = dp[n * (k - 1) + u_idx] + w as i64;
                dp[n * k + v_idx] = dp[n * k + v_idx].min(candidate);
            }
        }
    }

    (0..n).filter_map(|v| {
        if dp[n*n+v] == INF {
            return None;
        }

        (0..n)
            .filter(|&k| dp[n*k+v] != INF)
            .map(|k| Frac::new(dp[n*n+v] - dp[n*k+v], (n - k) as i64))
            .max()

    }).min().unwrap()
}

fn bellman_ford(graph: &WeightedGraph, vertices: &[usize], mean: Frac) -> Vec<i64> {
    let n = vertices.len();

    let mut local = vec![usize::MAX; graph.len()];

    for (i, &v) in vertices.iter().enumerate() {
        local[v] = i;
    }

    let mut dist = vec![0i64; n];

    let mut changed = true;
    while changed {
        changed = false;
        for (u_idx, &u) in vertices.iter().enumerate() {
            for &(v, w) in &graph[u] {
                let v_idx = local[v];

                if v_idx == usize::MAX {
                    continue;
                }

                let cost = mean.denom() * w as i64 - mean.num();
                let candidate = dist[u_idx] + cost;

                if candidate < dist[v_idx] {
                    dist[v_idx] = candidate;
                    changed = true;
                }
            }
        }
    }

    dist
}

fn build_critical_graph(
    graph: &WeightedGraph,
    vertices: &[usize],
    mean: Frac,
    potential: &[i64],
) -> Graph {
    let n = vertices.len();

    let mut local = vec![usize::MAX; graph.len()];

    for (i, &v) in vertices.iter().enumerate() {
        local[v] = i;
    }

    let mut critical = vec![Vec::new(); n];

    for (u_idx, &u) in vertices.iter().enumerate() {
        for &(v, w) in &graph[u] {
            let v_idx = local[v];

            if v_idx == usize::MAX {
                continue;
            }

            let reduced_cost =
                mean.denom() * w as i64
                - mean.num()
                + potential[u_idx]
                - potential[v_idx];

            if reduced_cost == 0 {
                critical[u_idx].push(v_idx);
            }
        }
    }

    critical
}

fn critical_cycle_vertices(graph: &[Vec<usize>]) -> Vec<usize> {
    let n = graph.len();

    struct Tarjan<'a> {
        graph: &'a [Vec<usize>],
        index: usize,
        indices: Vec<usize>,
        lowlink: Vec<usize>,
        stack: Vec<usize>,
        on_stack: Vec<bool>,
        result: Vec<usize>,
    }

    impl Tarjan<'_> {
        fn dfs(&mut self, u: usize) {
            self.indices[u] = self.index;
            self.lowlink[u] = self.index;
            self.index += 1;

            self.stack.push(u);
            self.on_stack[u] = true;

            for &v in &self.graph[u] {
                if self.indices[v] == usize::MAX {
                    self.dfs(v);

                    self.lowlink[u] =
                        self.lowlink[u].min(self.lowlink[v]);
                } else if self.on_stack[v] {
                    self.lowlink[u] =
                        self.lowlink[u].min(self.indices[v]);
                }
            }

            if self.lowlink[u] == self.indices[u] {
                let mut component = Vec::new();

                loop {
                    let v = self.stack.pop().unwrap();
                    self.on_stack[v] = false;
                    component.push(v);

                    if v == u {
                        break;
                    }
                }

                let has_cycle = component.len() > 1 || self.graph[u].contains(&u);
                if has_cycle {
                    self.result.extend(component);
                }
            }
        }
    }

    let mut tarjan = Tarjan {
        graph,
        index: 0,
        indices: vec![usize::MAX; n],
        lowlink: vec![0; n],
        stack: Vec::with_capacity(n),
        on_stack: vec![false; n],
        result: Vec::new(),
    };

    for u in 0..n {
        if tarjan.indices[u] == usize::MAX {
            tarjan.dfs(u);
        }
    }
    tarjan.result
}

fn minimum_mean_cycle(graph: &WeightedGraph, vertices: &[usize]) -> MinimumMeanCycle {
    let mean = karp(graph, vertices);
    let potential = bellman_ford(graph, &vertices, mean);
    let critical = build_critical_graph(graph, &vertices, mean, &potential);
    let local_vertices = critical_cycle_vertices(&critical);
    let result_vertices = local_vertices
        .into_iter()
        .map(|v| vertices[v])
        .collect();
    MinimumMeanCycle {
        mean,
        vertices: result_vertices
    }
}
