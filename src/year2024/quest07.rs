// part 3: assume power never reach 0

use challenge_utils::parallel::*;
use const_for::*;

type Race = Vec<(u8, Vec<u8>)>;

pub fn part1(input: &str) -> String {
    let race: Race = parse_race(input);
            
    let mut scores: Vec<_> = race
        .iter()
        .map(|r| (r.0, score(&r.1, 10)))
        .collect();

    scores.sort_unstable_by_key(|s| u32::MAX - s.1);

    String::from_utf8(scores.iter().map(|s| s.0).collect()).unwrap()
}

pub fn part2(input: &str) -> String {
    let race: Race = parse_race(input);

    let mut scores: Vec<_> = race
        .iter()
        .map(|r| (r.0, score2(&r.1, &FLATTEN_RACE, 10)))
        .collect();

    scores.sort_unstable_by_key(|s| u64::MAX - s.1);

    String::from_utf8(scores.iter().map(|s| s.0).collect()).unwrap()
}

pub fn part3(input: &str) -> u32 {
    let opponent_sequence = &parse_race(input)[0].1;
    let opponent_score = score2(opponent_sequence, &FLATTEN_RACE2, 11);

    SEQUENCES
        .as_slice()
        .par_iter()
        .map(|sequence| (score2(sequence, &FLATTEN_RACE2, 11) > opponent_score) as u32)
        .sum()
}

// 300043096
// 66433568
// 11332377664

fn parse_race(input: &str) -> Race {
    input
        .lines()
        .map(|line| {
            let mut it = line.bytes().step_by(2);
            let label = it.next().unwrap();
            let essences = it.collect();
            (label, essences)
        })
        .collect()
}

fn score(race: &[u8], segments: usize) -> u32 {
    let mut power =  10u32;
    let mut total = 0;
    for &essence in race.iter().cycle().take(segments) {
        match essence {
            b'+' => power += 1,
            b'-' => power = power.saturating_sub(1),
            _ => {},
        }
        total += power;
    }
    total
}

fn score2(sequence: &[u8], race: &[u8], loops: usize) -> u64 {
    let mut power =  10u64;
    let mut total = 0;
    for (&s1, &s2) in race.iter().cycle().zip(sequence.iter().cycle()).take(loops * race.len()) {
        match (s1, s2) {
            (b'+', _) => power += 1,
            (b'-', _) => power = power.saturating_sub(1),
            (_, b'+') => power += 1,
            (_, b'-') => power = power.saturating_sub(1),
            _ => {},
        }
        total += power;
    }
    //println!("score2: sequence={:?}, total={}", sequence, total);
    total
}

const RACE: &str = "S-=++=-==++=++=-=+=-=+=+=--=-=++=-==++=-+=-=+=-=+=+=++=-+==++=++=-=-=--
-                                                                     -
=                                                                     =
+                                                                     +
=                                                                     +
+                                                                     =
=                                                                     =
-                                                                     -
--==++++==+=+++-=+=-=+=-+-=+-=+-=+=-=+=--=+++=++=+++==++==--=+=++==+++-";

const FLATTEN_RACE: [u8; 2*(71+7)] = {
    let mut flatten_race = [0; _];
    let race = RACE.as_bytes();
    flat_race(&race, &mut flatten_race, 72);
    flatten_race
};

const RACE2: &str = "S+= +=-== +=++=     =+=+=--=    =-= ++=     +=-  =+=++=-+==+ =++=-=-=--
- + +   + =   =     =      =   == = - -     - =  =         =-=        -
= + + +-- =-= ==-==-= --++ +  == == = +     - =  =    ==++=    =++=-=++
+ + + =     +         =  + + == == ++ =     = =  ==   =   = =++=       
= = + + +== +==     =++ == =+=  =  +  +==-=++ =   =++ --= + =          
+ ==- = + =   = =+= =   =       ++--          +     =   = = =--= ==++==
=     ==- ==+-- = = = ++= +=--      ==+ ==--= +--+=-= ==- ==   =+=    =
-               = = = =   +  +  ==+ = = +   =        ++    =          -
-               = + + =   +  -  = + = = +   =        +     =          -
--==++++==+=+++-= =-= =-+-=  =+-= =-= =--   +=++=+++==     -=+=++==+++-";

const FLATTEN_RACE2: [u8; 340] = {
    let mut flatten_race = [0; _];
    let race = RACE2.as_bytes();
    flat_race(&race, &mut flatten_race, 72);
    flatten_race
};

const SEQUENCES: [[u8; 11]; 9240] = {
    let mut seqs = [[0; 11]; _];
    let mut sequence = [0; 11];
    let mut counts = [5, 3, 3];
    let mut index = 0;
    generate_sequences(&mut seqs, &mut sequence, 0, &mut counts, &mut index);
    seqs
};


const fn flat_race(race: &[u8], flatten_race: &mut[u8], width: usize) {
    let mut pos = 1;
    let mut index = 0;
    let offsets = [1, width, usize::MAX, 0usize.wrapping_sub(width)];
    let mut dir = 0;
    while race[pos] != b'S' {
        flatten_race[index] = race[pos];
        index += 1;
        let mut next_dir = (dir + 3) % 4;
        loop {
            let o = offsets[next_dir];
            let next_pos = pos.wrapping_add(o);
            if  next_pos < race.len() && !matches!(race[next_pos], b' ' | b'\n') {
                dir = next_dir;
                pos = next_pos;
                break;
            } else {
                next_dir = (next_dir + 1) % 4;
            }
        }
    }
    flatten_race[index] = b'S';
}

const fn generate_sequences(sequences: &mut [[u8; 11]], sequence: &mut [u8; 11], seq_index: usize, counts: &mut [usize; 3], index: &mut usize) {
    if seq_index == 11 {
        sequences[*index] = *sequence;
        *index += 1;
        return;
    }

    let colors = [b'+', b'-', b'='];

    const_for!(i in 0..3 => {
        if counts[i] > 0 {
            counts[i] -= 1;
            sequence[seq_index] = colors[i];
            generate_sequences(sequences, sequence, seq_index + 1, counts, index);
            counts[i] += 1;
        }
    });
}