pub fn part1(input: &str) -> usize {
    solve_part::<5>(input)
}

pub fn part2(input: &str) -> usize {
    solve_part::<9>(input)
}

pub fn part3(input: &str) -> usize {
    solve_part::<9>(input)
}

fn solve_part<const N: usize>(input: &str) -> usize {
    input.lines().map(|line| {
        let pairs: Vec<_> = line.as_bytes().chunks(4).map(|chk| {
            let x = (chk[0] - b'0' - 1) as usize;
            let y = (chk[2] - b'0' - 1) as usize;
            if chk[1] == b'<' { (x, y) } else { (y, x) }
        }).collect();
        solve_pairs::<N>(&pairs)
    }).sum()
}

fn solve_pairs<const N: usize>(pairs: &[(usize, usize)]) -> usize {
    let mut res = 0;
    let mut seen = [false; N];
    let mut cannot_be_last;
    for _ in 0..N {
        cannot_be_last = seen;
        for &(x, y) in pairs {
            if !seen[y] {
                cannot_be_last[x] = true;
            }
        }
        let last = cannot_be_last.iter().position(|c| !c).unwrap();
        seen[last] = true;
        res = 10 * res + last + 1
    }
    res
}