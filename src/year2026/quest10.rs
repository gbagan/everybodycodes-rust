use challenge_utils::grid::Grid;
use ahash::{HashMap, HashMapExt};
use arrayvec::ArrayVec;

const UP: u32 = 0;
const RIGHT: u32 = 1;
const DOWN: u32 = 2;
const LEFT: u32 = 3;
const MAX_GHOSTS: usize = 36;
const COLLISIONS: u64 = 1_000_000_000_000;

pub fn part1(input: &str) -> u64 {
    let mut arena = Arena::parse(input, u64::MAX);
    for _ in 0..10 {
        arena.step();
    }
    arena.collisions()
}

pub fn part2(input: &str) -> u64 {
    let mut arena = Arena::parse(input, 10_000);
    let mut round = 0;
    while !arena.ghosts.is_empty() {
        arena.step();
        round += 1;
    }
    round
}

pub fn part3(input: &str) -> u64 {
    let mut seen = HashMap::with_capacity(32000);
    let mut arena = Arena::parse(input, COLLISIONS);
    let mut round = 0;
    while !arena.ghosts.is_empty() {
        let hash = arena.hash();
        if let Some((prev_round, prev_ghosts)) = seen.insert(hash, (round, arena.ghosts.clone())) {
            let nb_cycles = arena.ghosts.iter().zip(&prev_ghosts).map(|(g, pg)| {
                (COLLISIONS - g.collisions).div_ceil(g.collisions - pg.collisions) - 1
            }).min().unwrap();
            round += nb_cycles * (round - prev_round);
            for (g, pg) in arena.ghosts.iter_mut().zip(&prev_ghosts) {
                g.collisions += nb_cycles * (g.collisions - pg.collisions);
            }
            seen.clear();
        }
        arena.step();
        round += 1;
    }
    round
}

#[derive(Clone, Copy)]
struct Ghost {
    position: usize,
    direction: u32,
    collisions: u64,
}

impl Ghost {
    fn new(position: usize, direction: u32) -> Self {
        Self { position, direction, collisions: 0 }
    }

    #[inline]
    fn turn_right(&mut self) {
        self.direction = (self.direction + 1) % 4
    }

    #[inline]
    fn face_opposite(&mut self) {
        self.direction ^= 2;
    }
}

struct Arena {
    grid: Grid<u8>,
    ghosts: Vec<Ghost>,
    max_collisions: u64
}

impl Arena {
    fn parse(input: &str, max_collisions: u64) -> Self {
        let mut grid = Grid::parse(input);
        let mut ghosts = Vec::new();
        for (idx, tile) in grid.values_mut().enumerate() {
            match *tile {
                b'^' => ghosts.push(Ghost::new(idx, UP)),
                b'v' => ghosts.push(Ghost::new(idx, DOWN)),
                b'<' => ghosts.push(Ghost::new(idx, LEFT)),
                b'>' => ghosts.push(Ghost::new(idx, RIGHT)),
                _ => {},
            }
            if *tile != b'#' { *tile = b'.' }
        }
        Arena { grid, ghosts, max_collisions }
    }

    fn hash(&self) -> ArrayVec<u16, MAX_GHOSTS> {
        self.ghosts.iter().map(|ghost| (ghost.position as u16) << 2 | ghost.direction as u16).collect() 
    }

    fn step(&mut self) {
        let width = self.grid.width();
        let offsets = [0usize.wrapping_sub(width), 1, width, 0usize.wrapping_sub(1)];        
        for ghost in &mut self.ghosts {
            let offset = offsets[ghost.direction as usize];
            if self.grid[ghost.position.wrapping_add(offset)] == b'#' {
                ghost.turn_right();
                ghost.collisions += 1;
            } else {
                ghost.position = ghost.position.wrapping_add(offset);
            }
            if ghost.collisions < self.max_collisions {
                self.grid[ghost.position] += 1;
            }
        }

        for ghost in &mut self.ghosts {
            if self.grid[ghost.position] > b'.' + 1 {
                ghost.collisions += 1;
                ghost.face_opposite();
            }
        }

        for ghost in &self.ghosts {
            self.grid[ghost.position] = b'.';
        }

        let mut i = 0;
        while i < self.ghosts.len() {
            if self.ghosts[i].collisions >= self.max_collisions {
                self.ghosts.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn collisions(&self) -> u64 {
        self.ghosts.iter().map(|ghost| ghost.collisions).sum()
    }
}