struct TrieNode<const N: usize> {
    is_word: bool,
    children: [u16; N]
}

pub struct Trie<const N: usize> {
    nodes: Vec<TrieNode<N>>,
}

impl<const N: usize> Trie<N> {
    pub fn with_capacity(n: usize) -> Self {
        let mut nodes = Vec::with_capacity(n);
        nodes.push(TrieNode { is_word: false, children: [0; _] });
        Self { nodes }
    }

    pub fn insert(&mut self, it: impl Iterator<Item=usize>) {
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

    pub fn longest_match(&self, it: impl IntoIterator<Item=usize>) -> usize {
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