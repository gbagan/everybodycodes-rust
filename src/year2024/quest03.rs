use crate::util::grid::Grid;

pub fn part1(input: &str) -> u32 {
    let mut grid = Grid::parse_with_padding(input, b'.');
    let offsets = grid.offsets();
    solve(&mut grid, &offsets)
}

pub fn part2(input: &str) -> u32 {
    part1(input)
}

pub fn part3(input: &str) -> u32 {
    let mut grid = Grid::parse_with_padding(input, b'.');
    let offsets = grid.offsets8();
    solve(&mut grid, &offsets)

}

fn solve(grid: &mut Grid<u8>, offsets: &[usize]) -> u32 {
    for c in grid.values_mut() {
        *c = if *c == b'#' { 1 } else { 0 };
    }

    for i in 1.. {
        let mut changed = false;
        for j in 0..grid.len() {
            if grid[j] == i && offsets.iter().all(|&o| grid[j+o] >= i) {
                grid[j] += 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    grid.values().map(|c| c as u32).sum()
}