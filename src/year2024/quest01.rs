pub fn part1(input: &str) -> u32 {
    input.trim().bytes().map(potions).sum()
}

pub fn part2(input: &str) -> u32 {
    solve::<2>(input)
}

pub fn part3(input: &str) -> u32 {
    solve::<3>(input)
}

fn potions(foe: u8) -> u32 {
    match foe {
        b'B' => 1,
        b'C' => 3,
        b'D' => 5,
        _ => 0
    }
}

fn potions2(foes: &[u8]) -> u32 {
    let n = foes.iter().filter(|&&c| c != b'x').count() as u32;
    n * (n.wrapping_sub(1)) + foes.iter().copied().map(potions).sum::<u32>() 
}

fn solve<const N: usize>(input: &str) -> u32 {
    input.as_bytes().as_chunks::<N>().0.into_iter().map(|p| potions2(p)).sum()
}