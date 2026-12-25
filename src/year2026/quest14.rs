// minimum spanning tree, Kruskal

use ahash::{HashMap, HashMapExt};

use crate::util::{grid::*, parallel::*, unionfind::*};

const OUTER: u8 = 31; // last non printable character

pub fn part1(input: &str) -> usize {
    let grid = Grid::parse(input);
    let width = grid.width();
    let height = grid.height();
    let mut total = width * (height + 1) + (width + 1) * height;
    for y in 0..height {
        for x in 0..width {
            let index = x + y * width;
            if x > 0 && grid[index] == grid[index-1] {
                total -= 1;
            }
            if y > 0 && grid[index] == grid[index-width] {
                total -= 1;
            }
        }
    }
    total
}

pub fn part2(input: &str) -> u32 {
    let mut edges = build_edges(input).1;
    kruskal(&mut edges)
}

pub fn part3(input: &str) -> u32 {
    let (seen, edges) = build_edges(input);
    let indices: Vec<_> =
        // start at 1 to keep the outer region
        (1..127 - OUTER - 1)
            .filter(|&u| seen[u as usize])
            .flat_map(|u| (u+1..128 - OUTER).filter_map(move |v| seen[v as usize].then_some((u, v))))
            .collect();

    indices
        .par_iter()
        .chunks(16)
        .map(|chunk| {
            let mut edges2 = Vec::with_capacity(edges.len());
            chunk.iter().map(|&(u, v)| {
                edges2.clear();
                edges2.extend(edges.iter().map(|&((uu, vv), w)| {
                    let w2 = if u == uu || v == uu || u == vv || v == vv { 0 } else { w };
                    ((uu, vv), w2)
                }));
                kruskal(&mut edges2)                
            }).min().unwrap()
        }).reduce(|| u32::MAX, |&x, &y| x.min(y))
}

fn build_edges(input: &str) -> ([bool; 128 - OUTER as usize], Vec<((u8, u8), u32)>) {
    let grid = Grid::parse_with_padding(input, OUTER);
    let height = grid.height();
    let width = grid.width();
    let mut edges = HashMap::new();
    let mut seen = [false; 128 - OUTER as usize];

    let mut insert = |u: u8, v: u8| {
        let (u, v) = if u < v { (u, v) } else { (v, u) };
        *edges.entry((u - OUTER, v - OUTER)).or_insert(0u32) += 1;
    };

    for y in 0..height {
        for x in 0..width {
            let index = x + y * width;
            seen[grid[index] as usize - OUTER as usize] = true;
            if x > 0 && grid[index] != grid[index-1] {
                insert(grid[index], grid[index-1]);
            }
            if y > 0 && grid[index] != grid[index-width] {
                insert(grid[index], grid[index-width]);
            }
        }
    }

    let edges = edges.iter().map(|(&k, &v)| (k, v)).collect();
    (seen, edges)
}

fn kruskal(edges: &mut [((u8, u8), u32)]) -> u32 {
    edges.sort_unstable_by_key(|p| p.1);
    let mut total = 0;
    let mut uf = UnionFind::new(128 - OUTER as usize);
    for ((u, v), weight) in edges {
        if uf.union(*u as usize, *v as usize) {
            total += *weight;
        }
    }

    total
}