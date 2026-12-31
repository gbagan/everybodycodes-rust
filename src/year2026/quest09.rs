use std::collections::VecDeque;
use challenge_utils::{iter::*, parser::*};

pub fn part1(input: &str) -> u64 {
    let mut branches = vec![];
    input
        .iter_unsigned()
        .tuples()
        .map(|(_, growth, limit)| growth_time(&mut branches, growth, limit))
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let mut queue1 = VecDeque::with_capacity(64);
    let mut queue2 = VecDeque::with_capacity(64);
    input
        .iter_unsigned()
        .tuples()
        .map(|(_, growth, limit)| growth_time_2(&mut queue1, &mut queue2, growth, limit))
        .sum()
}

pub fn part3(input: &str) -> u64 {
    part2(input)
}

fn growth_time(branches: &mut Vec<(u64, u64)>, growth: u64, limit: u64) -> u64 {
    branches.clear();
    branches.push((1, 0));
    let mut size = 0;
    for time in 0.. {
        if size >= limit {
            return time;
        }
        let n = branches.len();
        for i in 0..n {
            branches[i].1 += 1;
            size += branches[i].0;
            if branches[i].1 == growth {
                size += branches[i].0;
                branches.push((branches[i].0, 1));
                branches[i].0 *= 2;
                branches[i].1 /= 2;
            }
        }
    }
    unreachable!()
}

fn growth_time_2(queue1: &mut VecDeque<(u64, u64)>, queue2: &mut VecDeque<(u64, u64)>, growth: u64, limit: u64) -> u64 {
    let mut leaves = 1;
    let mut time = 1;
    queue1.clear();
    queue2.clear();
    queue1.push_back((growth, 0));
    queue2.push_back((growth, 1));
    while leaves < limit {
        let next1 = queue1[0].0;
        let next2 = queue2[0].0;
        time = next1.min(next2);
        let n =
              if next1 == time { queue1.pop_front().unwrap().1 } else { 0 }
            + if next2 == time { queue2.pop_front().unwrap().1 } else { 0 };
        leaves += n;
        queue1.push_back((time + growth - 1, n));
        queue2.push_back((time + growth / 2 + 1, 2 * n));
    }
    time
}