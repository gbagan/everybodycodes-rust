use crate::util::{parallel::*, parser::*};

const MAX_ENERGY: u32 = 1_000_000;

pub fn part1(input: &str) -> u32 {
    solve(input,5)
}

pub fn part2(input: &str) -> u32 {
    solve(input,10)
}

pub fn part3(input: &str) -> u32 {
    let (connections, entries) = parse_network(input);
    let network: Vec<_> = entries.iter().map(|&(energy, start, end)|
            (energy, &connections[start..end])
        ).collect();
    
    (0..network.len())
        .par_iter()
        .map(|start| solve2::<10, MAX_ENERGY>(&network, start))
        .reduce(|| 0, |&x, &y| x.max(y))
}

fn solve2<const STRENGTH: usize, const LIMIT: u32>(network: &[(u32, &[usize])], start: usize) -> u32 {
    let mut current = vec![[0; STRENGTH]; network.len()];
    let mut next = vec![[0; STRENGTH]; network.len()];
    let mut exploded = vec![false; network.len()];
    let mut energies: Vec<_> = network.iter().map(|e| e.0).collect(); 

    current[start][STRENGTH-1] = 1;

    let mut changed = true;
    while changed {
        changed = false;
        next.fill([0; _]);
        for (i, row) in current.iter().enumerate() {
            if exploded[i] {
                continue;
            }
            for (strength, &inpulse) in row.iter().enumerate() {
                if inpulse == 0 {   
                    continue;
                }
                energies[i] += (strength + 1) as u32 * inpulse;
                changed = true;
                if strength > 0 {
                    for &j in network[i].1 {
                        next[j][strength-1] += inpulse;
                    }
                }
            }
        }
        for (i, (exploded, &energy)) in exploded.iter_mut().zip(energies.iter()).enumerate() {
            if energy >= LIMIT && !*exploded {
                *exploded = true;
                for &j in network[i].1 {
                    next[j][STRENGTH-1] += 1;
                }
            }
        }

        std::mem::swap(&mut current, &mut next);

    }
    energies.iter().filter(|&&energy| energy < LIMIT).sum()
}


fn solve(input: &str, init_strength: u32) -> u32 {
    let (connections, entries) = parse_network(input);
    let network: Vec<_> = entries.iter().map(|&(energy, start, end)|
        (energy, &connections[start..end])
    ).collect();
    let mut current = vec![0; network.len()];
    let mut next = vec![0; network.len()];
    let start = (0..network.len()).max_by_key(|&i| network[i].1.len()).unwrap();
    // sum of initial energies
    let mut total = network.iter().map(|entry| entry.0).sum();

    current[start] = 1;
    total += init_strength;

    for strength in (1..init_strength).rev() {
        next.fill(0);
        for (i, &inpulse) in current.iter().enumerate() {
            if inpulse == 0 {   
                continue;
            }
            for &j in network[i].1 {
                next[j] += inpulse;
            }
        }
        total += strength * next.iter().sum::<u32>();
        std::mem::swap(&mut current, &mut next);
    }

    total
}

fn parse_network(input: &str) -> (Vec<usize>, Vec<(u32, usize, usize)>) {
    let lines: Vec<_> = input.lines().collect();
    let mut connections = Vec::with_capacity(10 * lines.len());
    let mut entries = Vec::with_capacity(lines.len());
    for &line in &lines {
        let mut it = line.iter_unsigned::<usize>().skip(1);
        let energy = it.next().unwrap() as u32;
        let start = connections.len();
        connections.extend(it.map(|conn| conn - 1));
        let end = connections.len();
        entries.push((energy, start, end));
    }
    (connections, entries)
}