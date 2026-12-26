pub fn part1(input: &str) -> usize {
    input.lines().map(solve_part1::<6>).sum()
}

pub fn part2(input: &str) -> usize {
    input.lines().map(solve::<10>).sum()
}

pub fn part3(input: &str) -> usize {
    part2(input)
}

fn solve_part1<const N: usize>(line: &str) -> usize {
    let mut degree = [0; N];
    for (x, _) in pairs(line) {
        degree[x] += 1;
    }
    let mut digits = [0; N];
    for (i, &deg) in degree.iter().enumerate() {
        digits[deg] = i;
    }
    digits[..N-1].iter().fold(0, |acc, &d| 10 * acc + d)
}

fn solve<const N: usize>(line: &str) -> usize {
    let mut adj = [0; N];
    let mut degree = [0; N];
    degree[0] = u32::MAX;
    let mut total = 0;

    for (x, y) in pairs(line) {
        adj[y] = adj[y] << 4 | x;
        degree[x] += 1;
    }
    let mut current = degree.iter().position(|&x| x == 0).unwrap();
    for _ in 0..N-1 {
        total = 10 * total + current;
        let mut next = usize::MAX;
        while adj[current] != 0 {
            let child = adj[current] & 15;
            adj[current] >>= 4;
            degree[child] -= 1;
            if degree[child] == 0 {
                next = child;
            }
        }
        current = next;
    }
    total
}

fn pairs(line: &str) -> impl Iterator<Item=(usize, usize)> {
    line.as_bytes().chunks(4).map(|chk| {
        let x = (chk[0] - b'0') as usize;
        let y = (chk[2] - b'0') as usize;
        if chk[1] == b'<' { (x, y) } else { (y, x) }
    })
}