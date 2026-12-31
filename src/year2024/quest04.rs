use challenge_utils::parser::ParserIter;

pub fn part1(input: &str) -> usize {
    let values: Vec<_> = input.iter_unsigned().collect();
    let min = values.iter().min().unwrap();
    let sum = values.iter().sum::<usize>();
    sum - min * values.len()
}

pub fn part2(input: &str) -> usize {
    part1(input)
}

pub fn part3(input: &str) -> u32 {
    let mut values = Vec::with_capacity(500);
    values.extend(input.iter_unsigned::<u32>()  );
    let mid= values.len() / 2;
    let median = *values.select_nth_unstable(mid).1;
    values.iter().map(|&v| v.abs_diff(median)).sum()
}