// vertex cover, maximum matching, Hopcroft-Karp algorithm

use std::collections::VecDeque;

use crate::util::grid::*;

pub fn part1(input: &str) -> usize {
    let mut grid = Grid::parse_with_padding(input, b'.');
    let mut total = 0;
    let width = grid.width();
    
    for i in 0..grid.len() {
        if grid[i] == b'.' {
            continue;
        }
        let w = grid.vec[i..].iter().position(|&tile| tile == b'.').unwrap();
        let h = (0..).position(|j| grid[i+width*j] == b'.').unwrap();
        total += w.min(h);
        for y in 0..h {
            grid.vec[i+width*y..i+width*y+w].fill(b'.');
        }
    }

    total
}

pub fn part2(input: &str) -> usize {
    let grid = Grid::parse_with_padding(input, b'.');   
    let graph = build_graph(&grid);
    graph.hopcroft_karp()
}

pub fn part3(input: &str) -> usize {
    part2(input)
}

fn build_graph(grid: &Grid<u8>) -> BipartiteGraph {
    let width = grid.width();
    let mut hbars = vec![u32::MAX; grid.len()];
    let mut vbars = vec![u32::MAX; grid.len()]; 

    let mut idx = 0;
    for (i, tile) in grid.values().enumerate() {
        if tile == b'.' {
            continue;
        } else if grid[i-1] == b'#' {
            hbars[i] = hbars[i-1];
        } else {
            hbars[i] = idx;
            idx += 1;
        }
    }

    let hbars_len = idx as usize;

    idx = 0;
    for (i, tile) in grid.values().enumerate() {
        if tile == b'.' {
            continue;
        } else if grid[i-width] == b'#' {
            vbars[i] = vbars[i-width];
        } else {
            vbars[i] = idx;
            idx += 1;
        }
    }

    let vbars_len = idx as usize;

    let mut graph = BipartiteGraph::new(hbars_len, vbars_len);
    for (&u, &v) in hbars.iter().zip(&vbars) {
        if u != u32::MAX { // and v != u32::MAX
            graph.add_edge(u as usize, v as usize);
        }
    }

    graph
}

struct BipartiteGraph {
    n: usize,
    m: usize,
    nbors: Vec<Vec<usize>>,
}

impl BipartiteGraph {
    fn new(n: usize, m: usize) -> Self {
        let nbors = vec![Vec::new(); n];
        Self { n, m, nbors }
    }

    fn add_edge(&mut self, u: usize, v: usize) {
        self.nbors[u].push(v);
        //self.nbors[v+self.n].push(u);
    }

    fn hopcroft_karp(&self) -> usize {
        let n = self.n;
        let m = self.m;
        let mut left_match = vec![usize::MAX; n];
        let mut right_match = vec![usize::MAX; m];
        let mut size = 0;
        let mut queue = VecDeque::new();
        let mut path = vec!();
        let mut dist = vec![u32::MAX; n];
        let mut it = vec![0; n];
        loop {
            queue.clear();
            for (u, (d, &m)) in dist.iter_mut().zip(&left_match).enumerate() {
                if m == usize::MAX {
                    *d = 0;
                    queue.push_back(u);
                };
            }
            let mut found = false;
            while let Some(u) = queue.pop_front() {
                for &v in &self.nbors[u] {
                    let w = right_match[v];
                    if w == usize::MAX {
                        found = true;
                    } else if dist[w] == u32::MAX {
                        dist[w] = dist[u] + 1;
                        queue.push_back(w);
                    } 
                }
            }
            if !found {
                return size;
            }
            for root in 0..n {
                if left_match[root] != usize::MAX {
                    continue;
                }
                path.clear();
                path.push(root);
                while let Some(&u) = path.last() {
                    if let Some(&v) = self.nbors[u].get(it[u]) {
                        it[u] += 1;
                        let w = right_match[v];
                        if w == usize::MAX {
                            for &uu in path.iter().rev() {
                                let vv = self.nbors[uu][it[uu]-1];
                                left_match[uu] = vv;
                                right_match[vv] = uu;
                            }
                            size += 1;
                            break;
                        }
                        if dist[w] == dist[u] + 1 {
                            path.push(w);
                        }
                    } else {
                        dist[u] = u32::MAX;
                        path.pop();
                    }
                }
            }
            dist.fill(u32::MAX);
            it.fill(0);
        }
    }
}