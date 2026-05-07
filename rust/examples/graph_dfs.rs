fn dfs(graph: &[Vec<usize>], v: usize, visited: &mut [bool], order: &mut Vec<usize>) {
    visited[v] = true;
    order.push(v);

    for &u in &graph[v] {
        if !visited[u] {
            dfs(graph, u, visited, order);
        }
    }
}

fn main() {
    let graph = vec![
        vec![1, 2],
        vec![0, 3, 4],
        vec![0, 3],
        vec![1, 2, 5],
        vec![1],
        vec![3],
    ];

    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    dfs(&graph, 0, &mut visited, &mut order);
    println!("DFS order: {:?}", order);
}
