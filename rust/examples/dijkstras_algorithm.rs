use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct Edge {
    to: usize,
    weight: u64,
}

fn dijkstra(graph: &[Vec<Edge>], src: usize) -> (Vec<u64>, Vec<Option<usize>>) {
    let n = graph.len();
    let mut dist = vec![u64::MAX; n];
    let mut prev: Vec<Option<usize>> = vec![None; n];
    dist[src] = 0;

    // Reverse turns BinaryHeap (max-heap) into a min-heap
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u64, src)));

    while let Some(Reverse((d, v))) = heap.pop() {
        if d > dist[v] {
            continue;
        }

        for edge in &graph[v] {
            let new_dist = dist[v] + edge.weight;
            if new_dist < dist[edge.to] {
                dist[edge.to] = new_dist;
                prev[edge.to] = Some(v);
                heap.push(Reverse((new_dist, edge.to)));
            }
        }
    }

    (dist, prev)
}

fn main() {
    let graph = vec![
        vec![Edge { to: 1, weight: 4 }, Edge { to: 2, weight: 2 }],
        vec![Edge { to: 3, weight: 3 }],
        vec![Edge { to: 1, weight: 1 }, Edge { to: 3, weight: 5 }],
        vec![Edge { to: 4, weight: 2 }],
        vec![],
    ];

    let (dist, _prev) = dijkstra(&graph, 0);
    let names = ["A", "B", "C", "D", "E"];
    for (i, &d) in dist.iter().enumerate() {
        println!("dist[{}] = {}", names[i], d);
    }
}
