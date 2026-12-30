use num_traits::{Num, Bounded};

pub fn postorder_dfs(graph: &[Vec<usize>], source: usize) -> Vec<usize> {
    let mut output = vec!();
    let mut visited = vec![false; graph.len()];
    postorder_dfs_aux(graph, &mut visited, &mut output, source); 
    output
}

fn postorder_dfs_aux(graph: &[Vec<usize>], visited: &mut Vec<bool>, output: &mut Vec<usize>, v: usize) {
    if visited[v] {
        return;
    }
    visited[v] = true;
    for &u in &graph[v] {
        postorder_dfs_aux(graph, visited, output, u);
    }
    output.push(v);
}

#[test]
fn postorder_dfs_test() {
    let graph = vec!(vec!(1, 2), vec!(3), vec!(3), vec!());
    assert_eq!(postorder_dfs(&graph, 0), vec!(3, 1, 2, 0));
}

pub fn dijkstra_with_buckets_and_tabulate<const N: usize, A, B, I> (
    table_len: usize,
    table_index: impl Fn(&A) -> usize,
    start: A,
    is_goal: impl Fn(&A) -> bool,
    successors: impl Fn(&A) ->I,
) -> Option<B> where
    I: Iterator<Item=(A, B)>,
    B: Copy + Num + Ord + Bounded + Into<usize>
{
    let mut seen = vec![B::max_value(); table_len];

    let mut buckets: [Vec<_>; N] = std::array::from_fn(|_| Vec::new());
    buckets[0].push((B::zero(), start));

    for index in 0.. {
        while let Some((dist, current)) = buckets[index % N].pop() {
            if is_goal(&current) {
                return Some(dist);
            }

            successors(&current).for_each(|(next, weight)| {
                let index = table_index(&next);
                let seen_dist = &mut seen[index];
                let next_dist = dist + weight;
                if next_dist < *seen_dist {
                    *seen_dist = next_dist;
                    buckets[next_dist.into() % N].push((next_dist, next));
                }
            });
        }
    }
    None
}

/* 
fn test() {
    let a = [0, 1u32, 2, 3];
    dijkstra_with_buckets_and_tabulate::<4, _, _, _>(
        0,
        |&d| d == 3,
        |&d| std::iter::once((1u16, d+1)),
        4,
        |&i| i as usize
    );
}
*/