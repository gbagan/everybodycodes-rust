use challenge_utils::parse::*;

pub fn part1(input: &str) -> u32 {
    let n = input.to_unsigned::<u32>();
    let m = n.isqrt() + 1;
    let base = 2 * m - 1; 
    let missing = m * m - n;
    base * missing
}

pub fn part2(input: &str) -> u64 {
    let n = input.to_unsigned::<u64>();
    solve_part2(n, 1111, 20_240_000)
}

pub fn part3(input: &str) -> u64 {
    let n = input.to_unsigned::<u64>();
    solve_part3(n, 10, 202_400_000, u32::MAX)
}

#[inline(always)]
fn solve_part2(priests: u64, acolytes: u64, available_blocks: u64) -> u64 {
    let mut width = 1;
    let mut thickness = 1;
    let mut blocks = 1;
    while blocks <= available_blocks {
        thickness = priests * thickness % acolytes;
        width += 2;
        blocks += width * thickness;
    }
    width * (blocks - available_blocks)
}

#[inline(always)]
fn solve_part3(priests: u64, acolytes: u64, available_blocks: u64, max_steps: u32) -> u64 {
    let mut thickness_table = vec![];
    let mut width = 1;
    let mut thickness = 1;
    let mut blocks = 1;
    let mut height = 1;
    let mut steps = 0;

    while blocks <= available_blocks && steps < max_steps {
        thickness_table.push(thickness);
        thickness = priests * thickness % acolytes + acolytes;
        width += 2;
        blocks += width * thickness;
        height += thickness;
        steps += 1;
    }

    let mut height2 = height;
    let mut inner = 0;
    for thickness in thickness_table {
        inner += 2 * (priests * width * height2 % 10);
        height2 -= thickness;
    }
    inner -= (priests * width * height) % 10;
    if blocks - inner < available_blocks {
        return solve_part3(priests, acolytes, available_blocks, steps - 1)
    }
    blocks - inner - available_blocks
}