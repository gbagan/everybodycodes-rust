use challenge_utils::parser::*;

pub fn part1(input: &str) -> u32 {
    input.iter_unsigned().map(complete_square).sum()
}

pub fn part2(input: &str) -> u32 {
    input.iter_unsigned().map(complete_square2).sum()
}

pub fn part3(input: &str) -> u32 {
    input.iter_unsigned().map(complete_square3).sum()
}

fn complete_square(n: u32) -> u32 {
    let m = (n-1).isqrt() + 1;
    m * m - n
}

fn complete_square2(n: u32) -> u32 {
    if n <= 8 { 8 - n } else { 3 - (n-1) % 4  }
}

fn complete_square3(n: u32) -> u32 {
    let m = (n.isqrt() + 1) | 1;
    m * m - n - 1
}