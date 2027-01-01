// subset sum

use challenge_utils::parse::*;

pub fn part1(input: &str) -> u32 {
    input.iter_unsigned().map(solve_part1).sum()
}

fn solve_part1(val: u32) -> u32 {
    match val {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 1,
        4 => 2,
        5 => 1,
        6 => 2,
        7 => 3,
        8 => 2,
        9 => 3,
        _ => val / 10 + solve_part1(val % 10)
    }
}

pub fn part2(input: &str) -> u32 {
    solve_part2(input, &[1, 3, 5, 10, 15, 16, 20, 24, 25, 30])
}

pub fn part3(input: &str) -> u32 {
    solve_part3(input, &[1, 3, 5, 10, 15, 16, 20, 24, 25, 30, 37, 38, 49, 50, 74, 75, 100, 101], 100)
}

fn solve_part2(input: &str, stamps: &[usize]) -> u32 {
    let beetles: Vec<usize> = input.iter_unsigned().collect();
    let max = *beetles.iter().max().unwrap() as usize;
    let mut table = vec![u32::MAX; max + stamps[stamps.len() - 1]];
    table[0] = 0;
    for i in 0..max {
        for &j in stamps {
            table[i+j] = table[i+j].min(table[i] + 1);
        }
    }

    beetles.iter().map(|&b| table[b]).sum()
}

fn solve_part3(input: &str, stamps: &[usize], max_diff: usize) -> u32 {
    let beetles: Vec<usize> = input.iter_unsigned().collect();
    let max = *beetles.iter().max().unwrap() as usize;
    let mut table = vec![u32::MAX; max / 2 + max_diff.div_ceil(2) + stamps[stamps.len() - 1]];
    table[0] = 0;
    for i in 0..max/2 + max_diff.div_ceil(2) {
        for &j in stamps {
            table[i+j] = table[i+j].min(table[i] + 1);
        }
    }

    beetles.iter().map(|&b| {
        let b1 = b / 2;
        let b2 = b.div_ceil(2);
        let dmax = max_diff / 2 - (b2 - b1);
        (0..=dmax).map(|d| table[b1 - d] + table[b2 + d]).min().unwrap()
    }).sum()
}