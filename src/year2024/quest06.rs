use ahash::{HashMap, HashMapExt};
use arrayvec::ArrayVec;

type Tree<'a> = HashMap<&'a str, ArrayVec<&'a str, 5>>;

pub fn solve<'a>(input: &'a str) -> Vec<String> {
    let mut tree: Tree = HashMap::with_capacity(20);
    let mut parent = HashMap::with_capacity(20);
    for line in input.lines() {
        let (node, children) = line.split_once(':').unwrap();
        let children: ArrayVec<_, _> = children.split(',').collect();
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

    let mut path = vec!["@".to_owned(), powerful_fruit.to_owned()];
    let mut current = powerful_fruit;
    while let Some(&par) = parent.get(current) {
        path.push(par.to_owned());
        current = par;
    }
    path.reverse();

    path
}

fn fill_height_table<'a>(tree: &'a Tree, current: &'a str, leaves_at_height: &mut [ArrayVec<&'a str, 2>], height: usize) {
    let Some(children) = tree.get(current) else { return }; 
    for &child in children {
        if child != "@" {
            fill_height_table(tree, child, leaves_at_height, height + 1);
        } else if leaves_at_height[height].len() < 2 {
            leaves_at_height[height].push(current);
        }
    }
}

pub fn part1(input: &str) -> String {
    solve(input).join("")
}

pub fn part2(input: &str) -> String {
    solve(input).iter().filter_map(|node| node.chars().next()).collect()
}

pub fn part3(input: &str) -> u32 {
    0
}
