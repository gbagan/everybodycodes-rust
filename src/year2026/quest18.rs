use challenge_utils::{iter::*, parser::*};

pub fn part1(input: &str) -> u64 {
    let it = input.iter_unsigned::<u64>().tuples().map(|(x, y)| (x, y, 1));
    solve(it, 10)
}

pub fn part2 (input: &str) -> u64 {
    let it = input.iter_unsigned::<u64>().tuples();
    solve(it, 200)
}

pub fn part3 (input: &str) -> u64 {
    let it = input.iter_unsigned::<u64>().tuples();
    solve(it, 2000)
}

#[inline(always)]
pub fn solve(it: impl Iterator<Item=(u64, u64, u64)>, capacity: usize) -> u64 {
    let mut stacks = Vec::with_capacity(capacity);
    let mut max = 0;
    for (x, y, w) in it { // input.iter_unsigned::<u64>().tuples() {
        while let Some(&(_, lasty, _)) = stacks.last() && lasty < max && lasty < y {
            stacks.pop();
        }
        stacks.push((x, y, w));
        max = max.max(y);
    }

    stacks.iter().map(|(_, y, w)| y * w).sum::<u64>()
    + stacks.array_windows().map(|[(x1, y1, w1), (x2, y2, _)]|
        (x2 - x1 - w1) * y1.min(y2)
    ).sum::<u64>()
}