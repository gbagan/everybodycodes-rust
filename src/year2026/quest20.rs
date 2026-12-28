use crate::util::iter::*;

const SEGMENTS: [u32; 128] = {
    let mut table  = [0; 128];
    table[b'0' as usize] = 6;
    table[b'1' as usize] = 2;
    table[b'2' as usize] = 5;
    table[b'3' as usize] = 5;
    table[b'4' as usize] = 4;
    table[b'5' as usize] = 5;
    table[b'6' as usize] = 6;
    table[b'7' as usize] = 3;
    table[b'8' as usize] = 7;
    table[b'9' as usize] = 6;
    table[b'A' as usize] = 6;
    table[b'+' as usize] = 2;
    table[b'=' as usize] = 2;
    table[b'-' as usize] = 1;
    table
};

pub fn part1(input: &str) -> u32 {
    input
        .lines()
        .filter(|&line| is_valid(line))
        .map(|line| line.bytes().map(|c|SEGMENTS[c as usize]).sum::<u32>())
        .sum()
}

pub fn part2(input: &str) -> String {
    to_base11(part1(input))
}

pub fn part3(input: &str) -> u32 {
    0
}

fn is_valid(line: &str) -> bool {
    let line = line.as_bytes();
    let (c1, op1, c2, _, c3, op2, c4) = line.split(|&c| c == b' ').next_tuple().unwrap();
    let c1 = from_base11(c1);
    let c2 = from_base11(c2);
    let c3 = from_base11(c3);
    let c4 = from_base11(c4);
    let res1 = if op1 == b"+" { c1 + c2 } else { c1 - c2 };
    let res2 = if op2 == b"+" { c3 + c4 } else { c3 - c4 };
    res1 == res2
}

fn from_base11(token: &[u8]) -> u32 {
    token.iter().fold(0, |acc, &c|
        11 * acc + if c == b'A' { 10 } else {  (c - b'0') as u32 }
    )
}

fn to_base11(mut number: u32) -> String {
    let mut res = Vec::new();
    while number != 0 {
        let rem = number % 11;
        number /= 11;
        res.push(if rem == 10 { b'A' } else { b'0' + rem as u8 });
    }
    res.reverse();
    String::from_utf8(res).unwrap()
}
