package main

import "fmt"

func bfs(graph [][]int, start int) []int {
	visited := make([]bool, len(graph))
	order := []int{}
	queue := []int{start}
	visited[start] = true

	for len(queue) > 0 {
		v := queue[0]
		queue = queue[1:]
		order = append(order, v)

		for _, u := range graph[v] {
			if !visited[u] {
				visited[u] = true
				queue = append(queue, u)
			}
		}
	}
	return order
}

func shortestPaths(graph [][]int, start int) []int {
	dist := make([]int, len(graph))
	for i := range dist {
		dist[i] = -1
	}
	dist[start] = 0
	queue := []int{start}

	for len(queue) > 0 {
		v := queue[0]
		queue = queue[1:]

		for _, u := range graph[v] {
			if dist[u] == -1 {
				dist[u] = dist[v] + 1
				queue = append(queue, u)
			}
		}
	}
	return dist
}

func main() {
	graph := [][]int{
		{1, 2},    // 0 → 1, 2
		{0, 3, 4}, // 1 → 0, 3, 4
		{0, 3},    // 2 → 0, 3
		{1, 2, 5}, // 3 → 1, 2, 5
		{1},       // 4 → 1
		{3},       // 5 → 3
	}

	fmt.Println("BFS order:", bfs(graph, 0))
	fmt.Println("Shortest distances from 0:", shortestPaths(graph, 0))
}
