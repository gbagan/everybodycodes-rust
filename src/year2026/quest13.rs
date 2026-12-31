use challenge_utils::{iter::*, math::*, parser::*};

struct Hand {
    speed: i64,
    current: i64,
    mov: i64
}

pub fn part1(input: &str) -> i64 {
    input.split("\n\n").map(solve).sum()
}

pub fn part2(input: &str) -> i64 {
    part1(input)
}

pub fn part3(input: &str) -> i64 {
    part1(input)
}

fn solve(input: &str) -> i64 {
    let (hands, direction, current, mov) = input
        .split_ascii_whitespace()
        .skip(1)
        .step_by(2)
        .next_tuple()
        .unwrap();

    let hands: [i64; 3] = hands.split(":").map(|token| token.to_unsigned()).next_chunk().unwrap();
    let clockwise: [bool; 3] = direction.split(":").map(|token| token == "CW").next_chunk().unwrap();
    let current: [i64; 3] = current.split(":").map(|token| token.to_unsigned()).next_chunk().unwrap();
    let mov: [i64; 3] = mov.split(":").map(|token| token.to_unsigned()).next_chunk().unwrap();

    let lcm = hands[0].lcm(hands[1]).lcm(hands[2]);

    let mk_hand = |i: usize| {
        let g = lcm / hands[i];
        Hand {
            speed: if clockwise[i] { g } else { -g },
            current: g * current[i],
            mov: mov[i],
        }
    };

    let mut hands = [mk_hand(0), mk_hand(1), mk_hand(2)];
    hands.sort_unstable_by_key(|h| h.mov);

    [(0, 1), (0, 2), (1, 2)]
        .iter()
        .map(|&(i, j)| signals(&hands[i], &hands[j], lcm))
        .sum()
}

fn signals(hand1: &Hand, hand2: &Hand, lcm: i64) -> i64 {
    let start_diff = hand2.current - hand1.current;
    let mid_diff = start_diff + hand1.mov * (hand2.speed - hand1.speed);
    let end_diff = mid_diff + hand2.speed * (hand2.mov - hand1.mov);

    let f = |start: i64, end: i64| {
        let sign = (end - start).signum();
        (sign * end).div_euclid(lcm) - (sign * start).div_euclid(lcm)
    };

    f(start_diff, mid_diff) + f(mid_diff, end_diff)
}