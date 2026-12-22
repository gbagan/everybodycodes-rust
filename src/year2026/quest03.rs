pub fn part1(input: &str) -> u32 {
    input.as_bytes().chunks(14).map(|line| {
        let a = (line[4] - b'0') as u32;
        let b = (line[5] - b'0') as u32;
        let c = (line[6] - b'0') as u32;
        let e = (line[9] - b'0') as u32;
        let f = (line[10] - b'0') as u32;
        let g = (line[11] - b'0') as u32;
        let h = (line[12] - b'0') as u32;
        a * a * a * e + b * b * f + c * g + h
    }).sum()
}

pub fn part2(input: &str) -> u64 {
    input.lines().map(|line| {
        let (s1, s2) = line.as_bytes()[4..].split_once(|&c| c == b' ').unwrap();
        s1
            .iter()
            .rev()
            .cycle()
            .zip(s2.iter().rev())
            .enumerate()
            .map(|(i, (&a, &b))|
                ((a - b'0') as u64).pow(i as u32) * (b - b'0') as u64
            ).sum::<u64>()
    }).sum()
}

struct Part3Input {
    powers: Vec<u64>,
    candidate: Vec<u64>,
    ceils: Vec<u64>
}


pub fn part3(input: &str) -> u64 {
    let mut p3input = Part3Input { powers: Vec::new(), candidate: Vec::new(), ceils: Vec::new() };
    input.lines().map(|line| iso2_score(line, &mut p3input)).sum()
}

fn iso2_score(input: &str, p3: &mut Part3Input) -> u64 {
    let (s1, s2) = input.as_bytes()[5..].split_once(|&c| c == b' ').unwrap();
    p3.powers.clear();
    p3.candidate.clear();
    p3.ceils.clear();
    p3.powers.extend((0..s2.len()).map(|i|
        ((s1[s1.len() - 1 - i % s1.len()] - b'0') as u64).pow(i as u32)
    ));
    p3.ceils.push(0);
    for i in 1..p3.powers.len() {
        p3.ceils.push(p3.ceils[i - 1] + 9 * p3.powers[i - 1]);
    }
    p3.candidate.extend(s2.iter().rev().map(|c| (c - b'0') as u64));
    let score = p3.powers.iter().zip(&p3.candidate).map(|(&a, &b)| a * b).sum();
    if is_there_smaller(p3, score, s2.len() - 1, false) { 0 } else { score }
}

fn is_there_smaller(p3: &Part3Input, score: u64, idx: usize, is_smaller: bool) -> bool {
    let p = p3.powers[idx];
    if idx == 0 {
        return is_smaller && score <= 9
    }
    let last = if is_smaller { 9 } else { p3.candidate[idx] };
    for digit in 0..=last {
        if p * digit > score {
            break;
        }
        let score2 = score - p * digit;
        if p3.ceils[idx] < score2 {
            continue;
        }
        let is_smaller2 = is_smaller || digit < p3.candidate[idx];
        if is_there_smaller(p3, score2, idx - 1, is_smaller2) {
            return true;
        }
    }
    false
}