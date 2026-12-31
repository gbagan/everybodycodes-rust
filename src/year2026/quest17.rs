use std::collections::VecDeque;
use challenge_utils::grid::*;

const SOUTH: usize = 0;
const WEST: usize = 1;
const NORTH: usize = 2;
//const EAST: usize = 3;

pub fn part1(input: &str) -> u32 {
    let mut grid = Grid::parse_with_padding(input, b'.');
    let width = grid.width();
    let offsets = grid.offsets();
    let start = width + 1;
    let end = grid.len() - width - 2;
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    while let Some((current, dist)) = queue.pop_front() {
        if current == end {
            return dist;
        }
        for &offset in &offsets {
            let next = current + offset;
            if grid[next] == b'#' {
                grid[next] = b'.';
                queue.push_back((next, dist + 1));
            }
        }
    }
    unreachable!()
}

pub fn part2(input: &str) -> u32 {
    let grid = Grid::parse_with_padding(input, b'.');
    let start = grid.width() + 1;
    shortest_distance(&grid, start, start, SOUTH)
}

pub fn part3(input: &str) -> u32 {
    let grid = Grid::parse_with_padding(input, b'.');
    let width = grid.width();
    let start = width + 1;
    let end = grid.len() - 1;
    shortest_distance(&grid, start, end, SOUTH).min(shortest_distance(&grid, end, start, NORTH))
}

fn shortest_distance(grid: &Grid<u8>, start: usize, end: usize, mut direction: usize) -> u32 {
    let width = grid.width();
    let offsets = [width, usize::MAX, 0usize.wrapping_sub(width), 1];
    let to_check = [
        // the first must be . and the second must be #
        (offsets[WEST], 0),  // SOUTH
        (offsets[WEST] + offsets[NORTH], offsets[WEST]), //WEST
        (offsets[NORTH], offsets[WEST] + offsets[NORTH]), // NORTH
        (0, offsets[NORTH]) // EAST
    ];
    let mut current = start + offsets[direction];
    let mut steps = 1;
    while current != end {
        direction =
            (3..6)
                .map(|i| (direction + i) % 4)
                .find(|&i| {
                    let (o1, o2) = to_check[i];
                    grid[current+o1] == b'.' && grid[current+o2] == b'#'
                })
                .unwrap();
        current += offsets[direction];
        steps += 1;
    }
    steps
}