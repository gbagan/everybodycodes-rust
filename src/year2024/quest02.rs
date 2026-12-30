// tries, prefix trees

use crate::util::grid::*;

pub fn part1(input: &str) -> u32 {
    let (needles, text) = input.split_once("\n\n").unwrap();
    let needles = needles.as_bytes();
    let text = text.as_bytes();
    let (_, needles) = needles.split_once(|&c| c == b':').unwrap();
    let mut total = 0;
    for needle in needles.split(|&c| c == b',') {
        let mut slice = text;
        while let Some(i) = slice.iter().position(|&c| c == slice[0]) {
            total += slice[i..].starts_with(needle) as u32;
            slice = &slice[i+1..];
        }
    }

    total
}

pub fn part2(input: &str) -> usize {
    let (needles, text) = input.split_once("\n\n").unwrap();
    let trie = parse_trie(needles);
    let text = text.as_bytes();
    let mut symbols = vec![false; text.len()];

    for i in 0..text.len() {
        let n = trie.longest_match(text[i..].iter().map(|&c| to_index(c)));
        symbols[i..i+n].fill(true);
    }
    symbols.iter().filter(|&&b| b).count()
}


pub fn part3(input: &str) -> usize {
    let (needles, grid) = input.split_once("\n\n").unwrap();
    let trie = parse_trie(needles);
    let grid = Grid::parse(grid);
    let width = grid.width();
    let len = grid.len();
    let mut symbols = vec![false; len];

    for y in (0..len).step_by(width) {
        let text_slice = &grid[y..y+width];
        let symbols_slice = &mut symbols[y..y+width];
        for i in 0..width {
            let n = trie.longest_match((i..).map(|j| to_index(text_slice[j % width]))); 
            for j in i..i+n {
                symbols_slice[j % width] = true;
            }
        }
    }

    for i in 0..len {
        let n = trie.longest_match((i..len).step_by(width).map(|j| to_index(grid[j]))); 
        for j in (i..).step_by(width).take(n) {
            symbols[j] = true;
        }
    }

    symbols.iter().filter(|&&b| b).count()
}

fn to_index(c: u8) -> usize {
    (c - b'A') as usize
}

fn parse_trie(text: &str) -> Trie<26> {
    let (_, needles) = text.as_bytes().split_once(|&c| c == b':').unwrap();
    let mut trie = Trie::with_capacity(1000);

    for needle in needles.split(|&c| c == b',') {
        trie.insert(needle.iter().map(|&c| to_index(c)));
        trie.insert(needle.iter().rev().map(|&c| to_index(c)));
    }

    trie
}



struct TrieNode<const N: usize> {
    is_word: bool,
    children: [u16; N]
}

struct Trie<const N: usize> {
    nodes: Vec<TrieNode<N>>,
}

impl<const N: usize> Trie<N> {
    fn with_capacity(n: usize) -> Self {
        let mut nodes = Vec::with_capacity(n);
        nodes.push(TrieNode { is_word: false, children: [0; _] });
        Self { nodes }
    }

    fn insert(&mut self, it: impl Iterator<Item=usize>) {
        let mut node_index =  0;
        for c in it {
            match self.nodes[node_index].children[c] { 
                0 => {
                    let size = self.nodes.len();
                    self.nodes.push(TrieNode { is_word: false, children: [0; N] });
                    self.nodes[node_index].children[c] = size as u16;
                    node_index = size;
                },
                n => node_index = n as usize
            }
        }
        self.nodes[node_index].is_word = true;
    }

    fn longest_match(&self, it: impl IntoIterator<Item=usize>) -> usize {
        let mut longest = 0;
        let mut counter = 0;
        let mut node_index = 0;
        for idx in it {
            if idx >= N {
                break;
            }
            match self.nodes[node_index].children[idx] { 
                0 => break,
                idx => node_index = idx as usize
            }
            counter += 1;
            if self.nodes[node_index].is_word {
                longest = counter;
            }
        }
        longest
    }
}