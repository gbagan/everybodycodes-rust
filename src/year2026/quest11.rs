// sum of distances

use challenge_utils::{iter::*, parallel::*, parse::*};
use const_for::*;

pub fn part1(input: &str) -> u32 {
    let graph = parse_graph(input, 1);
    let d = cycle_strain(graph.order() as u32, 1);
    let d2 = graph.sum_of_distances();
    d - d2
}

pub fn part2(input: &str) -> u32 {
    let graph = parse_graph(input, 3);
    let matrix = DistMatrix::from_graph(&graph);
    let n = graph.order();
    let candidates: Vec<_> = (0..n-4).flat_map(|i| (i+4..n).map(move |j| (i, j))).collect();
    
    let best = candidates
        .par_iter()
        //.num_threads(8)
        .map(|&(i, j)|
            if graph.has_edge(i, j) {
                u32::MAX
            } else {
                matrix.sum_with_edge(i, j)
            }
        )
        .min(u32::MAX);
    let d = cycle_strain(n as u32, 3);
    d - best
}

pub fn part3(input: &str) -> u32 {
    let graph = parse_graph(input, 3);
    let n = graph.order() / 8;
    let best = MATCHINGS
        .par_iter()
        .map(|matching| {
            (0..n)
                .map(|start| {
                    let mut graph = graph.clone();
                    for &(u, v) in matching {
                        graph.add_edge(start + u * n, start + v * n); 
                    }
                    graph.sum_of_distances()
                })
                .min()
                .unwrap()
        })
        .min(u32::MAX);
    let d = cycle_strain(graph.order() as u32, 3);
    d - best
}


fn parse_graph(input: &str, k: usize) -> Graph {
    let mut it = input.iter_unsigned::<usize>();
    let portals: usize = it.next().unwrap();
    let mut graph = Graph::cycle(portals, k);
    for (u, v) in it.tuples() {
        graph.add_edge(u-1, v-1);
    }
    graph
}

#[derive(Clone)]
struct Graph {
    nbors: Vec<u128>,
}

impl Graph {
    fn new(n: usize) -> Self {
        Graph { nbors: vec![0; n] }
    }
    
    fn cycle(n: usize, k: usize) -> Self {
        let mut graph = Graph::new(n);
        for i in 0..n {
            for j in 1..=k {
                graph.add_edge(i, (i + j) % n);
            }
        }
        graph
    }

    fn add_edge(&mut self, u: usize, v: usize) {
        self.nbors[u] |= 1 << v;
        self.nbors[v] |= 1 << u;
    }

    fn has_edge(&self, u: usize, v: usize) -> bool {
        self.nbors[u] & (1 << v) != 0
    }

    fn sum_of_distances(&self) -> u32 {
        let mut total = 0;
        let n = self.order();
        for i in 0..n {
            let mut visited = 1u128 << i;
            let mut frontier = visited;
            let mut distance = 0;
            while frontier != 0 {
                total += distance * frontier.count_ones();
                let mut neighbors = 0;
                while frontier != 0 {
                    let v = frontier.trailing_zeros() as usize;
                    frontier &= frontier - 1;
                    neighbors |= self.nbors[v];
                }
                let next = neighbors & !visited;
                visited |= next;
                frontier = next;
                distance += 1;
            }
        }
        total
    }

    fn order(&self) -> usize {
        self.nbors.len()
    }
}

fn cycle_strain(n: u32, k: u32) -> u32 {
    let m = (n - 1) / 2;
    let p = 2 * (1..=m).map(|i| i.div_ceil(k)).sum::<u32>()
            + if n.is_multiple_of(2) { n.div_ceil(2*k) } else { 0 };
    n * p
}

#[derive(Clone)]
struct DistMatrix {
    mat: Vec<u8>,
    width: usize,
}

impl DistMatrix {
    fn from_graph(graph: &Graph) -> Self {
        let width = graph.order();
        let mut mat = vec![0; width * width];

        for u in 0..width {
            let mut visited = 1u128 << u;
            let mut frontier = visited;
            let mut distance = 0;
            while frontier != 0 {
                let mut neighbors = 0;
                while frontier != 0 {
                    let v = frontier.trailing_zeros() as usize;
                    mat[u * width + v] = distance;
                    mat[v * width + u] = distance;
                    frontier &= frontier - 1;
                    neighbors |= graph.nbors[v];
                }
                let next = neighbors & !visited;
                visited |= next;
                frontier = next;
                distance += 1;
            }
        }
        Self { width, mat }
    }

    fn _add_edge(&mut self, u: usize, v: usize) {
        let width = self.width;
        for x in 0..width {
            for y in x+1..width {
                let d1 = self.mat[x + y * width];
                let d2 = 1 + self.mat[x + u * width] + self.mat[v + y * width];
                let d3 = 1 + self.mat[x + v * width] + self.mat[u + y * width];
                let d = d1.min(d2).min(d3);
                self.mat[x + y * width] = d;
                self.mat[y + x * width] = d;
            }
        }
    }

    fn sum_with_edge(&self, u: usize, v: usize) -> u32 {
        let width = self.width;
        2 * (0..width)
            .flat_map(|x| (x+1..width).map(move |y| {
                let d = self.mat[x + y * width];
                let d1 = 1 + self.mat[x + u * width] + self.mat[v + y * width];
                let d2 = 1 + self.mat[x + v * width] + self.mat[u + y * width];
                d.min(d1).min(d2) as u32
            }))
            .sum::<u32>()
    }
}


const MATCHINGS: [[(usize, usize); 4]; 105] = {
    const fn next_not_seen(seen: &[bool; 8]) -> usize {
        let mut i = 0;
        while i < 8 {
            if !seen[i] {
                return i
            }
            i += 1
        }
        unreachable!()
    }
    
    let mut matchings = [[(0, 0); 4]; _];
    let mut seen = [false; 8];
    seen[0] = true;
    let mut index = 0;
    const_for!(i2 in 1..8 => {
        if seen[i2] {
            continue;
        }
        seen[i2] = true;
        let i3 = next_not_seen(&seen);
        seen[i3] = true;
        const_for!(i4 in 1..8 => {
            if seen[i4] {
                continue;
            }
            seen[i4] = true;
            let i5 = next_not_seen(&seen);
            seen[i5] = true;
            const_for!(i6 in 1..8 => {
                if seen[i6] {
                    continue;
                }
                seen[i6] = true;
                let i7 = next_not_seen(&seen);
                seen[i7] = true;
                let i8 = next_not_seen(&seen);
                matchings[index] = [(0, i2), (i3, i4), (i5, i6), (i7, i8)];
                seen[i6] = false;
                seen[i7] = false;
                index += 1;
            });
            seen[i4] = false;
            seen[i5] = false;
        });
        seen[i2] = false;
        seen[i3] = false;
    });

    matchings
};