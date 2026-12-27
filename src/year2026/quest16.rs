pub fn part1(input: &str) -> u32 {
    solve(input, 1).0
}

pub fn part2(input: &str) -> usize {
    solve(input, 10).1
}

pub fn part3(input: &str) -> usize {
    solve(input, 100).1
}

fn solve(input: &str, copies: usize) -> (u32, usize) {
    let input = input.trim();
    let mut shelf = Vec::with_capacity(10 * input.len());
    for _ in 0..copies {
        shelf.extend(input.bytes());
    }
    let mut output = Vec::with_capacity(shelf.len());
    
    let mut iterations = 0;
    let mut flips = 0;

    while let Some(&first) = shelf.first() {
        output.clear();
        let mut slice = shelf.as_slice();
        loop {
            let Some(i) = slice.iter().position(|&c| c != first) else { break }; 
            slice = &slice[i..];
            let j  = slice.iter().rposition(|&c| c == first).map(|j| j+1).unwrap_or(0);
            let (s1, s2) = slice.split_at(j);
            output.extend(s2.iter().rev());
            if s1.is_empty() {
                break;
            }
            slice = s1;
            iterations += 1;
            flips += slice.len();

            let Some(i) = slice.iter().rposition(|&c| c != first) else { break };
            slice = &slice[..i+1];
            let j = slice.iter().position(|&c| c == first).unwrap_or(slice.len());
            let (s1, s2) = slice.split_at(j);
            output.extend(s1);
            if s2.is_empty() {
                break;
            }
            slice = s2;
            iterations += 1;
            flips += slice.len();
        }
        output.reverse();
        std::mem::swap(&mut shelf, &mut output);
    }
    (iterations, flips)
}