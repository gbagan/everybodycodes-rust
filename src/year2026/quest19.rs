use const_for::*;

use crate::util::foreach_permutation;

const K: usize = 0;
const C: usize = 1;
const M: usize = 2;
const Y: usize = 3;

const N1: usize = 4;
const N2: usize = 5;
const N3: usize = 6;
const N4: usize = 7;

const R: usize = 8;
const B: usize = 9;
const G: usize = 10;

const MIX: [usize; 16] = {
    let mut table = [0; 16];
    const_for!(c1 in 0..4 => {
        const_for!(c2 in 0..4 => {
            let res = match (c1, c2) {
                _ if c1 == c2 => c1,
                (K, _) | (_, K) => K,
                (C, M) | (M, C) => B,
                (C, Y) | (Y, C) => G,
                (M, Y) | (Y, M) => R,
                _ => 0
            };
            table[c1 | c2 << 2] = res;
        })
    });
    table
};

const INDEX: [usize; 128] = {
    let mut table = [usize::MAX; _];
    table[b'K' as usize] = K;
    table[b'C' as usize] = C;
    table[b'M' as usize] = M;
    table[b'Y' as usize] = Y;
    table[b'1' as usize] = N1;
    table[b'2' as usize] = N2;
    table[b'3' as usize] = N3;
    table[b'4' as usize] = N4;
    table
};

pub fn part1(input: &str) -> u64 {
    score(&build_pair_counts(input), &[])
}

pub fn part2(input: &str) -> u64 {
    let pair_occurences = build_pair_counts(input);

    let mut table = [0, 1, 2, 3];
    let mut best = 0;
    foreach_permutation(&mut table, |perm| {
        best = best.max(score(&pair_occurences, perm));
    });
    best
}

pub fn part3(input: &str) -> u64 {
    let mut counts = [0; 128];
    for c in input.bytes() {
        counts[c as usize] += 1;
    }

    let ks = counts[b'K' as usize];
    let cs = counts[b'C' as usize];
    let ms = counts[b'M' as usize];
    let ys = counts[b'Y' as usize];

    let sum = cs + ms + ys;
    let avg = sum / 3;
    if ks >= avg {
        let avg = sum / 2;
        ks * avg * (avg + (sum % 2))
    } else {
        let remainder = sum % 3;
        avg * (avg + remainder / 2) * (avg + (remainder > 0) as u64)
    }
}

fn build_pair_counts(input: &str) -> Vec<(usize, usize, u64)> {
    let input = input.trim().as_bytes();
    let mid = input.len() / 2;
    let grid1 = &input[..mid-1];
    let grid2 = &input[mid+1..];
    let mut counts= [0; 32];
    for (&c1, &c2) in grid1.iter().zip(grid2) {
        if c1 == b'\n' {
            continue;
        }
        counts[INDEX[c1 as usize] | INDEX[c2 as usize] << 2] += 1;
    }

    let mut pair_counts = Vec::new();
    for i in 0..4 {
        for j in 0..8 {
            let o = counts[i | j << 2];
            if o > 0 {
                pair_counts.push((i, j, o));
            }
        }
    }
    pair_counts
}

fn score(pair_counts: &[(usize, usize, u64)], perm: &[usize]) -> u64 {    
    let mut mix_counts = [0; 11];
    for &(c1, mut c2, count) in pair_counts {
        if c2 >= N1 {
            c2 = perm[c2-N1];
        }
        mix_counts[MIX[c1 | c2 << 2]] += count;
    }

    let mut first = 0;
    let mut second = 0;
    let mut third = 0;
    for n in mix_counts {
        if n <= third {
            continue;
        } else if n <= second {
            third = n;
        } else if n <= first {
            third = second;
            second = n;
        } else {
            third = second;
            second = first;
            first = n;
        }
    }

    first * second * third
}
