use crate::util::{iter::*, parser::*};

pub fn part1(input: &str) -> usize {
    let results: Vec<(usize, usize, usize, usize)> = input.iter_unsigned().tuples().collect();
    let max = results.iter().map(|p| p.0).max().unwrap();
    let mut scores = vec![0; max];
    for &(id, _, _, time) in &results {
        scores[id-1] += time;
    }
    scores.sort_unstable();
    scores.iter().enumerate().map(|(i, &time)| (i+1) * time).sum()
}

pub fn part2(input: &str) -> usize {
    let results: Vec<(usize, usize, usize, usize)> = input.iter_unsigned().tuples().collect();
    let max = results.iter().map(|p| p.0).max().unwrap();
    let mut scores = vec![(0i32, 0); max];
    for &(id, _, _, time) in &results {
        scores[id-1].0 -= 1;
        scores[id-1].1 += time;
    }
    scores.sort_unstable();
    scores.iter().enumerate().map(|(i, (_, time))| (i+1) * time).sum()
}

pub fn part3(input: &str) -> usize {
    let mut results: Vec<(usize, usize, usize, usize)> = input.iter_unsigned().tuples().collect();
    results.sort_unstable();

    let id_max = results.last().unwrap().0;

    // group by id and quest    
    for group in results.chunk_by_mut(|r1, r2| r1.0 == r2.0 && r1.1 == r2.1) {
        let mut prev = 0;
        for (_, _, _, time) in group {
            *time += prev;
            prev = *time;
        }
    }

    results.sort_unstable_by_key(|&(_, quest, part, time)| (quest, part, time));

    let mut scores = vec![0; id_max];

    // group by quest and part
    for group in results.chunk_by(|t1, t2| t1.1 == t2.1 && t1.2 == t2.2) {
        let award = 50 * group[0].2;
        for (idx, &(id, _,  _, time)) in enumerate_with_tie(group.iter(), |p| p.3) {
            scores[id-1] += award.saturating_sub(idx);
        }
    }

    scores.sort_unstable();

    enumerate_with_tie(scores.iter().rev(), |&&i| i)
        .map(|(idx, score)| (idx + 1) * score)
        .sum()
}


// 100, 100, 99, 98, 98, 97  --->  (0, 100), (0, 100), (2, 99), (3, 98), (3, 98), (5, 97)
fn enumerate_with_tie<A, I, F>(it: I, score_fn: F) -> impl Iterator<Item = (usize, A)> 
    where
        I: Iterator<Item = A>,
        F: Fn(&A) -> usize,
        A: Copy,
{
    let mut previous_score = usize::MAX;
    let mut previous_index = usize::MAX;
    it.enumerate().map(move |(idx, val)| {
        let score = score_fn(&val);
        if score == previous_score {
            (previous_index, val)
        } else {
            previous_score = score;
            previous_index = idx;
            (idx, val)
        }
    })
}