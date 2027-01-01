use challenge_utils::hash::*;
use arrayvec::ArrayVec;

type Tree<'a, const N: usize> = HashMap<&'a str, ArrayVec<&'a str, N>>;

pub fn part1(input: &str) -> String {
    solve::<true, 3>(input, 20)
}

pub fn part2(input: &str) -> String {
    solve::<false, 6>(input, 1000)
}

pub fn part3(input: &str) -> String {
    solve::<false, 7>(input, 5000)
}

pub fn solve<'a, const PART1: bool, const N: usize>(input: &'a str, capacity: usize) -> String {
    let mut tree: Tree<'a, N> = HashMap::with_capacity(capacity);
    let mut parent = HashMap::with_capacity(capacity);
    for line in input.lines() {
        let (node, children) = line.split_once(':').unwrap();
        if node == "BUG" || node == "ANT" {
            continue;
        }
        let children: ArrayVec<_, N> = children.split(',').filter(|s| s != &"BUG" && s != &"ANT").collect();
        for &child in &children {
            if child != "@" {
                parent.insert(child, node);
            }
        }
        tree.insert(node, children);
    }

    let mut leaves_at_height = vec![ArrayVec::new(); 20];

    fill_height_table(&tree, "RR", &mut leaves_at_height, 0);

    let powerful_fruit = leaves_at_height
        .iter()
        .find(|leaves| leaves.len() == 1)
        .unwrap()[0];

    let mut path = vec!["@", powerful_fruit];
    let mut current = powerful_fruit;
    while let Some(&par) = parent.get(current) {
        path.push(par);
        current = par;
    }
    path.reverse();

    if PART1 {
        path.join("")   
    } else {
        path.iter().map(|s| s.chars().next().unwrap()).collect()
    }
}

fn fill_height_table<'a, const N: usize>(tree: &'a Tree<'a, N>, current: &'a str, leaves_at_height: &mut [ArrayVec<&'a str, 2>], height: usize) {
    let Some(children) = tree.get(current) else { return }; 
    for &child in children {
        if child != "@" {
            fill_height_table(tree, child, leaves_at_height, height + 1);
        } else if leaves_at_height[height].len() < 2 {
            leaves_at_height[height].push(current);
        }
    }
}