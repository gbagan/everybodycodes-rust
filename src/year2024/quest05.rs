use std::collections::VecDeque;
use ahash::{HashMap, HashMapExt};
use challenge_utils::parse::*;

type Col = u32;

pub fn part1(input: &str) -> u32 {
    let mut dance = [0; 4];
    let mut len = 0;
    for (i, val) in input.bytes().step_by(2).enumerate() {
        dance[i % 4] += ((val - b'0') as u32) << (4 * (i / 4));
        len += 1;
    }
    len /= 4;

    for i in 0..10 {
        let clapper = dance[i % 4] % 16;
        dance[i % 4] >>= 4;

        let len = if i % 4 == 3 { len - 1 } else { len };
        let insert_index = (if clapper <= len { clapper - 1 } else { 2 * len - clapper + 1}) as usize;
        insert(&mut dance[(i + 1) % 4], insert_index, clapper);
    }

    dance.iter().fold(0, |acc, &v| 10 * acc + v % 16)
}

fn insert(column: &mut Col, i: usize, val: Col) {
    let mask = (1 << (4 * i)) - 1;
    let before =  *column & mask;
    let after = (*column & !mask) << 4;
    *column = before | val << (4 * i) | after;
}

pub fn part2(input: &str) -> usize {
    let mut dance = Dance::parse(input);
    let mut counter = HashMap::with_capacity(300_000);

    loop {
        let shouted = dance.shouted(100); 
        let count = counter.entry(shouted).or_insert(0u32);
        *count += 1;
        if *count == 2024 {
            return dance.round * shouted as usize
        }
        dance.step();
    }
}

pub fn part3(input: &str) -> u64 {
    let mut dance = Dance::parse(input);
    let mut best = 0;
    for _ in 0..10_000 {
        dance.step();
        let shouted = dance.shouted(10_000);
        best = best.max(shouted);
    }
    best
}

struct Dance {
    columns: [VecDeque<u32>; 4],
    len: usize,
    round: usize,
}

impl Dance {
    fn parse(input: &str) -> Self {
        let mut columns: [VecDeque<u32>; 4] = std::array::from_fn(|_| VecDeque::new());
        for (i, val) in input.iter_unsigned().enumerate() {
            columns[i % 4].push_back(val);
        }
        let len = columns[0].len();
        Dance { columns, len, round: 0 }
    }

    fn step(&mut self) {
        let round = self.round;
        let clapper = self.columns[round % 4].pop_front().unwrap();
        let len = if round % 4 == 3 { self.len - 1 } else { self.len };
        let index = (clapper as usize - 1) % (2 * len);
        let index = if index <= len { index } else { 2 * len - index };
        self.columns[(round+1) % 4].insert(index, clapper);
        self.round += 1;
    }

    fn shouted(&self, base: u64) -> u64 {
        self.columns.iter().fold(0, |acc, col| base * acc + col[0] as u64)
    }
}