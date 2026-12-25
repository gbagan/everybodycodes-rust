// minimum spanning tree, Kruskal

use ahash::{HashMap, HashMapExt};

use crate::util::{grid::*, parallel::*, unionfind::*};

type Edge = ((u8, u8), u32);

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
    let edges = build_edges(input).1;
    kruskal(&edges)
}

pub fn part3(input: &str) -> u32 {
    let (seen, edges) = build_edges(input);
    let indices: Vec<_> =
        // start at 1 to skip the outer region
        (1..127 - OUTER - 1)
            .filter(|&u| seen[u as usize])
            .flat_map(|u| (u+1..128 - OUTER).filter_map(move |v| seen[v as usize].then_some((u, v))))
            .collect();

    indices
        .par_iter()
        .chunks(16)
        .map(|chunk| {
            let mut edges2 = edges.clone(); // Vec::with_capacity(edges.len()); //edges.clone(); 
            chunk.iter().map(|&(u, v)| {
                reorder(edges.iter().copied().rev(), &mut edges2, u, v);
                kruskal(&edges2)
            }).min().unwrap()
        }).reduce(|| u32::MAX, |&x, &y| x.min(y))
}

fn build_edges(input: &str) -> ([bool; 128 - OUTER as usize], Vec<Edge>) {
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

    let mut edges: Vec<_> = edges.iter().map(|(&k, &v)| (k, v)).collect();
    edges.sort_unstable_by_key(|p| p.1);
    (seen, edges)
}

fn kruskal(edges: &[Edge]) -> u32 {
    let mut total = 0;
    let mut uf = UnionFind::new(128 - OUTER as usize);
    for ((u, v), weight) in edges {
        if uf.union(*u as usize, *v as usize) {
            total += *weight;
        }
    }

    total
}

#[inline]
fn reorder<I>(it: I, arr: &mut [Edge], u: u8, v: u8) where I: Iterator<Item=Edge> {
    let mut start = 0;
    let mut end = arr.len() - 1;
    for ((uu, vv), w) in it {
        if u == uu || v == uu || u == vv || v == vv {
            arr[start] = ((uu, vv), 0);
            start += 1;
        } else {
            arr[end] = ((uu, vv), w);
            end -= 1;
        }
    }
}