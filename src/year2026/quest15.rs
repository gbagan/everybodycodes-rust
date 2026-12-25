use std::collections::VecDeque;

use crate::util::{foreach_permutation, grid::*};

const WALL: u8 = 255;
const EMPTY: u8 = 254;

pub fn part1(input: &str) -> u32 {
    let mut grid = Grid::parse(input);
    let mut tiles = vec![0, 0];

    for (idx, tile) in grid.values_mut().enumerate() {
        match *tile {
            b'#' => *tile = WALL,
            b'S' => { tiles[0] = idx; *tile = 0  },
            b'E' => { tiles[1] = idx; *tile = 1 },
            b'@' => { *tile = tiles.len() as u8; tiles.push(idx); },
            _ => *tile = EMPTY,
        }
    }

    let len = tiles.len();
    let mut matrix = vec![0u32; len * len];
    let mut seen = vec![255u8; grid.len()];
    let mut queue = VecDeque::new();
    for &start in &tiles {
        bfs(&grid, &mut queue, &mut matrix, len, &mut seen, start);
    }

    let mut indices: Vec<_> = (2..len).collect();
    let mut best = u32::MAX;
    foreach_permutation(&mut indices, |perm| {
        let travel = matrix[perm[0]] + matrix[len + perm[perm.len()-1]]
            + perm.array_windows().map(|&[i, j]| matrix[len * i + j]).sum::<u32>();
        //println!("{travel} {} {}",  matrix[perm[0]],  matrix[len + perm[perm.len()-1]]);
        best = best.min(travel);
    });

    best
}

// 157 incorrect

fn bfs(grid: &Grid<u8>, queue: &mut VecDeque<(usize, u32)>,  matrix: &mut [u32], len: usize, seen: &mut [u8], start: usize) {
    let width = grid.width();
    let d_indices = [1, width, usize::MAX, 0-width];
    let start_idx = grid[start] as usize;
    queue.clear();
    queue.push_back((start, 0));
    seen[start] = start_idx as u8;
    while let Some((current, dist)) = queue.pop_front() {
        for &d in &d_indices {
            let next = current + d;
            let next_tile = grid[next];
            if next_tile == WALL || seen[next] == start_idx as u8 {
                continue
            }
            seen[next] = start_idx as u8;
            if grid[next] < EMPTY {
                matrix[start_idx * len + grid[next] as usize] = dist + 1;
            }
            queue.push_back((next, dist + 1));
        }
    }
}

pub fn part2(input: &str) -> u32 {
    0
}

pub fn part3(input: &str) -> u32 {
    0
}