use crate::util::{iter::*, parallel::*};

pub fn part1(input: &str) -> u32 {
    input.lines().map(|line| score(line, is_valid)).sum()
}

pub fn part2(input: &str) -> String {
    to_base11(part1(input))
}

pub fn part3(input: &str) -> String {
    let lines: Vec<_> = input.lines().collect(); 
    let sum = lines.par_iter().map(|line| score(line, is_fixable)).sum();
    to_base11(sum)
}

#[inline]
fn score(line: &str, filter: fn(eq: &[u8]) -> bool) -> u32 {
    if filter(line.as_bytes()) {
        line.bytes().map(segments).sum::<u32>()
    } else {
        0
    }
}

fn is_valid(equation: &[u8]) -> bool {
    let (c1, op1, c2, _, c3, op2, c4) = equation.split(|&c| c == b' ').next_tuple().unwrap();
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

fn is_fixable(line: &[u8]) -> bool {
    if is_valid(line) {
        return true;
    }
    let mut equation = line.to_vec();
    for i in 0..equation.len() {
        let old = equation[i];
        for &new in change_segment(old) {
            equation[i] = new;
            if is_valid(&equation) {
                return true;
            }
        }
        equation[i] = old;
    }

    for i in 0..equation.len() {
        let old1 = equation[i]; 
        for &new1 in put_segment(old1) {
            equation[i] = new1;
            for j in 0..equation.len() {
                if i != j {
                    let old2 = equation[j];
                    for &new2 in remove_segment(old2) {
                        equation[j] = new2;
                        if is_valid(&equation) {
                            return true;
                        }
                    }
                    equation[j] = old2;
                }
            }
        }
        equation[i] = old1;
    }

    false
}


fn segments(c: u8) -> u32 {
    match c {
       b'8' => 7,
        b'0' | b'6' | b'9' | b'A' => 6,
        b'2' | b'3' | b'5' => 5,
        b'4' => 4,
        b'7' => 3,
        b'1' | b'+' | b'=' => 2,
        b'-' => 1,
        _ => 0
    }
}

fn change_segment(c: u8) -> &'static [u8] {
    match c {
        b'0' => b"69A",
        b'2' => b"3",
        b'3' => b"25",
        b'5' => b"3",
        b'6' => b"09A",
        b'9' => b"06A",
        b'A' => b"069",
        _ => b"",
    }
}

fn put_segment(c: u8) -> &'static [u8] {
    match c {
        b'0' | b'6' | b'9' | b'A' => b"8",
        b'1' => b"7",
        b'3' => b"9",
        b'5' => b"69",
        b'-' => b"+",
        _ => b"",
    }
}

fn remove_segment(c: u8) -> &'static [u8] {
    match c {
        b'6' => b"5",
        b'7' => b"1",
        b'8' => b"069A",
        b'9' => b"35",
        b'+' => b"-",
        _ => b"",
    }
}