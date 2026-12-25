use crate::util::grid::Grid;

const FLAG: u8 = 16;
const INFINITY: u32 = u32::MAX;

pub fn part1(input: &str) -> usize {
    solve::<1>(input)
}

pub fn part2(input: &str) -> usize {
    solve::<2>(input)
}

pub fn part3(input: &str) -> usize {
    solve::<3>(input)
}

pub fn solve<const PART: u32>(input: &str) -> usize {
    let mut grid = Grid::parse_with_padding(input, b'.');
    let width = grid.width();
    let height = grid.height();
    let d_indices = [
        1,
        width,
        width-1,
        width+1,
        0usize.wrapping_sub(1),
        0usize.wrapping_sub(width),
        0usize.wrapping_sub(width+1),
        1usize.wrapping_sub(width),
    ];

    let mut degree = Grid::new(width, height, FLAG);
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let index = y * width + x;
            for delta in  d_indices {
                degree[index] += (grid[index.wrapping_add(delta)] == b'1') as u8;
            }
        }
    }

    let center =  width * (height / 2) + width / 2;
    let n = propagate::<b'#', b'1', 5, INFINITY>(&mut grid, &mut degree, &[center]);
    if PART == 1 {
        return n;
    }

    degree.vec.fill(FLAG);
    let sand_cells: Vec<_> = (0..grid.len())
        .filter(|&cell| grid[cell] == b'#' && d_indices.iter().any(|&d| grid[cell.wrapping_add(d)] != b'#'))
        .collect();
    let n = propagate::<b'=', b'=', 5, INFINITY>(&mut grid, &mut degree, &sand_cells);
    if PART == 2 {
        return n;
    }
    
    let ranges = [
        (0usize.wrapping_sub(2*width+1), 0usize.wrapping_sub(2*width-2)),
        (0usize.wrapping_sub(width+2), 0usize.wrapping_sub(width-3)),
        (0usize.wrapping_sub(1), 3),
        (width-2, width+3),
        (2*width-1, 2*width+2)
    ];
    let mut init_trees = Vec::new();
    for y in 3..height-3 {
        for x in 3..width-3 {
            let index = y * width + x;
            if ranges.iter().all(|&(start, end)|
                grid.vec[index.wrapping_add(start)..index.wrapping_add(end)].iter().all(|&c| c == b'#')
            ) {
                init_trees.push(index);
            }
        }
    }
    for (i, c) in degree.values_mut().enumerate() {
        *c =
            if grid[i] == b'#' && d_indices.iter().all(|&d| grid[i.wrapping_add(d)] != b'=') {
                FLAG
            } else {
                0
            };
    }

    propagate::<b'@', b'@', 4, 2>(&mut grid, &mut degree, &init_trees)
}

fn propagate<const NEW_CELL: u8, const COUNTED_CELL: u8, const THRESHOLD: u8, const STEPS: u32>(grid: &mut Grid<u8>, degree: &mut Grid<u8>, seeds: &[usize]) -> usize {
    let width = grid.width();
        let d_indices = [
            1,
            width,
            width-1,
            width+1,
            0usize.wrapping_sub(1),
            0usize.wrapping_sub(width),
            0usize.wrapping_sub(width+1),
            1usize.wrapping_sub(width),
        ];
   
    let mut new_cells: Vec<_> = Vec::with_capacity(width * grid.height());
    new_cells.extend(seeds.iter().map(|&seed| (seed, 0)));
    for &cell in seeds {
        degree[cell] &= !FLAG;
    }

    let mut start = 0;
    let mut end = new_cells.len();

    for _ in 0..STEPS {
        if start == end {
            break;
        }
        for index in start..end {
            let (cell, step) = new_cells[index];
            let c = (grid[cell] != COUNTED_CELL) as u8;
            grid[cell] = NEW_CELL;
            for &delta in &d_indices {
                let nbor = cell.wrapping_add(delta);
                degree[nbor] += c;
                if degree[nbor] >= FLAG + THRESHOLD {
                    degree[nbor] &= !FLAG;
                    new_cells.push((nbor, step+1));
                }
            }
        }
        start = end;
        end = new_cells.len();
    }

    new_cells.len()
}