use crate::util::grid::*; 

pub fn part1(input: &str) -> u32 {
    let grid = Grid::parse(input);
    let width = grid.width();
    let height = grid.height();
    count_energy(&grid, width+1, top_left_starts(width as i32, height as i32))
}

pub fn part2(input: &str) -> u32 {
    let grid = Grid::parse(input);
    let width = grid.width();
    let height = grid.height();
    count_energy(&grid, width+1, top_left_starts(width as i32, height as i32))
    + count_energy(&grid, width-1, top_right_starts(width as i32, height as i32))
    + count_energy(&grid, 2, left_starts(width as i32, height as i32))
    + count_energy(&grid, 0usize.wrapping_sub(2), right_starts(width as i32, height as i32))
    + count_energy(&grid, 1usize.wrapping_sub(width), bottom_left_starts(width as i32, height as i32))
    + count_energy(&grid, 0usize.wrapping_sub(width+1), bottom_right_starts(width as i32, height as i32))
}


pub fn part3(input: &str) -> u32 {
    let mut grid = Grid::parse(input);
    let width = grid.width();
    let height = grid.height();
    let top_left_starts: Vec<_> = top_left_starts(width as i32, height as i32).collect();
    let top_right_starts: Vec<_> = top_right_starts(width as i32, height as i32).collect();
    let left_starts: Vec<_> = left_starts(width as i32, height as i32).collect();
    let right_starts: Vec<_> = right_starts(width as i32, height as i32).collect();
    let bottom_left_starts: Vec<_> = bottom_left_starts(width as i32, height as i32).collect();
    let bottom_right_starts: Vec<_> = bottom_right_starts(width as i32, height as i32).collect();
    
    let steps_and_starts = [
        (width+1, top_left_starts),
        (width-1, top_right_starts),
        (0usize.wrapping_sub(2), right_starts),
        (0usize.wrapping_sub(width+1), bottom_right_starts),
        (1usize.wrapping_sub(width), bottom_left_starts),
        (2, left_starts),
    ];
    let mut counter = 0;
    let mut new_warriors = 0;
    for (step, starts) in steps_and_starts.iter().cycle() {
        counter += count_energy_and_update(&mut grid, &mut new_warriors, *step, &starts);
        if new_warriors >= 100_000 {
            break;
        }
    }
    counter
}

fn count_energy<I>(grid: &Grid<u8>, step: usize, it: I) -> u32 where I: Iterator<Item=(i32, i32, i32)> {
    let mut counter = 0;

    for (x, y, steps) in it {
        let mut index = x as usize + y as usize * grid.width();
        let mut shadow = b'0';
        for _ in 0..steps {
            let ent = grid[index];
            counter += (ent > shadow) as u32;
            shadow = ent.max(shadow) - 1;
            index += step;
        }
    }
    counter
}

#[inline(always)]
fn count_energy_and_update(grid: &mut Grid<u8>, new_warriors: &mut u32, step: usize, slice: &[(i32, i32, i32)]) -> u32 {
    let mut counter = 0;
    let width = grid.width();

    for &(x, y, steps) in slice {
        let mut index = x as usize + y as usize * width;
        let mut shadow = b'0';
        for _ in 0..steps {
            let ent = &mut grid[index];
            let next_shadow = (*ent).max(shadow) - 1;
            if  *ent <= b'0' {
                *ent += 1;
            } else if *ent > shadow {
                counter += 1;
                *ent += 1;
                if *ent > b'9' {
                    *new_warriors += 1;
                    *ent = const { b'0' - 2 };
                }
            }
            shadow = next_shadow;
            index += step;
        }
    }
    counter
}

fn top_left_starts(width: i32, height: i32) -> impl Iterator<Item=(i32, i32, i32)> {
    let mid_width = width as i32 / 2;
    let mid_height = height as i32 / 2;
    (0..=mid_width).map(move |x| {
        let y = mid_height - x;
        if y >= 0 { (x, y, height - y) } else { (x - y, 0, height + y) }
    })
}

fn top_right_starts(width: i32, height: i32) -> impl Iterator<Item=(i32, i32, i32)> {
    let mid_width = width as i32 / 2;
    let mid_height = height as i32 / 2;
    (0..=mid_width).map(move |x| {
        let y = mid_height - x;
        if y >= 0 { (width - x - 1, y, height - y) } else { (width - x + y - 1, 0, height + y) }
    })
}

fn bottom_left_starts(width: i32, height: i32) -> impl Iterator<Item=(i32, i32, i32)> {
    let mid_width = width as i32 / 2;
    let mid_height = height as i32 / 2;
    (0..=mid_width).map(move |x| {
        let y = mid_height - x;
        if y >= 0 { (x, height - y - 1, height - y) } else { (x - y, height - 1, height + y) }
    })
}

fn bottom_right_starts(width: i32, height: i32) -> impl Iterator<Item=(i32, i32, i32)> {
    let mid_width = width as i32 / 2;
    let mid_height = height as i32 / 2;
    (0..=mid_width).map(move |x| {
        let y = mid_height - x;
        if y >= 0 { (width - x - 1, height - y - 1, height - y) } else { (width - x + y - 1, height - 1, height + y) }
    })
}

fn left_starts(width: i32, height: i32) -> impl Iterator<Item=(i32, i32, i32)> {
    let mid_width = width as i32 / 2;
    let mid_height = height as i32 / 2;
    (0..height).map(move |y| {
        let x = (mid_height - y).abs();
        (x, y, mid_width + 1 - x)
    })
}

fn right_starts(width: i32, height: i32) -> impl Iterator<Item=(i32, i32, i32)> {
    let mid_width = width as i32 / 2;
    let mid_height = height as i32 / 2;
    (0..height).map(move |y| {
        let x = (mid_height - y).abs();
        (width - 1 - x, y, mid_width + 1 - x)
    })
}