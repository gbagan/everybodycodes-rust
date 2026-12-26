use std::collections::VecDeque;

use crate::util::{grid::*, heap::MinHeap};

type Compacted = Vec<[Vec<(usize, u32, u32)>; 4]>;

const WALL: u8 = 255;
const EMPTY: u8 = 254;
const EAST: usize = 0;
//const SOUTH: usize = 1;
//const WEST: usize = 2;
//const NORTH: usize = 3;
const START: usize = 0;
const END: usize = 1;

pub fn part1(input: &str) -> u32 {
    let mut grid = Grid::parse(input);
    let compacted = build_compacted(&mut grid);
    let len = compacted.len();

    let mut best = u32::MAX;    
    let missing_tiles = ((1 << len) - 1) & !(1 << START);
    min_path(&compacted, START, EAST, missing_tiles, 0, &mut best);
    best
}

pub fn part2(input: &str) -> u32 {
    let mut grid = Grid::parse(input);
    let compacted = build_compacted(&mut grid);
    let len = compacted.len();

    let mut seen = vec![[[u32::MAX; 4]; 2027]; len];
    let mut heap = MinHeap::with_capacity(1024);
    heap.push(0, (START, EAST, 2027u32));  // 2027 because E is not a sulphur

    // dijkstra
    while let Some((dist, (position, direction, sulphur))) = heap.pop() {
        if position == END && sulphur == 0 {
            return dist;
        }
        for other_dir in (0..4).filter(|&d| d != (direction ^ 2)) {
            for &(next_pos, next_dir, weight) in &compacted[position][other_dir] {
                let next_sulphur = sulphur.saturating_sub(1);
                let seen_dist = &mut seen[next_pos][next_sulphur as usize][next_dir as usize];
                let next_dist = dist + weight;
                if next_dist < *seen_dist {
                    *seen_dist = next_dist;
                    heap.push(next_dist, (next_pos, next_dir as usize, next_sulphur));
                }
            }
        }
    }
    unreachable!()
}

// 18743

fn build_compacted(grid: &mut Grid<u8>) -> Compacted {
    let mut tiles = vec![0, 0];
    for (idx, tile) in grid.values_mut().enumerate() {
        match *tile {
            b'#' => *tile = WALL,
            b'S' => { tiles[0] = idx; *tile = START as u8  },
            b'E' => { tiles[1] = idx; *tile = END as u8 },
            b'@' => { *tile = tiles.len() as u8; tiles.push(idx); },
            _ => *tile = EMPTY,
        }
    }

    let len = tiles.len();
    let mut compacted: Vec<[_; 4]> = vec![std::array::from_fn(|_| vec!()); len];
    let mut seen = vec![false; grid.len()];
    let mut queue = VecDeque::new();
    bfs(&grid, &mut queue, &mut compacted[START][EAST], &mut seen, tiles[START], EAST);
    for start in 2..len {
        for dir in 0..4 {
            bfs(&grid, &mut queue, &mut compacted[start][dir], &mut seen, tiles[start], dir);
        }
    }

    compacted
}


fn min_path(adj: &[[Vec<(usize, u32, u32)>; 4]], position: usize, direction: usize, missing_tiles: u64, dist: u32, best: &mut u32) {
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

    for other_dir in (0..4).filter(|&d| d != (direction ^ 2)) {
        for &(next_pos, next_dir, weight) in &adj[position][other_dir] {
            if missing_tiles & 1 << next_pos != 0 {
                min_path(
                    adj,
                    next_pos,
                    next_dir as usize,
                    missing_tiles & !(1 << next_pos),
                    dist + weight,
                    best
                );
            }
        }
    }
}

fn bfs(grid: &Grid<u8>, queue: &mut VecDeque<(usize, usize, u32)>, adj: &mut Vec<(usize, u32, u32)>, seen: &mut [bool], start: usize, direction: usize) {
    let offsets = grid.offsets();
    let next = start + offsets[direction];
    match  grid[next] {
        WALL => return,
        c if c < EMPTY => { adj.push((c as usize, direction as u32, 1)); return }
        _ => {},
    }
    seen.fill(false);
    queue.clear();
    queue.push_back((next, direction, 1));
    //seen[start] = true;
    seen[next] = true;
    while let Some((current, dir, dist)) = queue.pop_front() {
        for (next_dir, &offset) in offsets.iter().enumerate() {
            if next_dir == dir ^ 2 {
                continue;
            }
            let next = current + offset;
            if grid[next] == WALL || seen[next] {
                continue
            }
            if grid[next] < EMPTY {
                adj.push((grid[next] as usize, next_dir as u32, dist + 1));
            } else {
                queue.push_back((next, next_dir, dist + 1));
                seen[next] = true;
            }
        }
    }
}

pub fn part3(input: &str) -> u32 {
    0
}