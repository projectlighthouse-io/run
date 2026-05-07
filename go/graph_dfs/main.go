package main

import "fmt"

func dfs(graph [][]int, v int, visited []bool, order *[]int) {
	visited[v] = true
	*order = append(*order, v)

	for _, u := range graph[v] {
		if !visited[u] {
			dfs(graph, u, visited, order)
		}
	}
}

func dfsIterative(graph [][]int, start int) []int {
	visited := make([]bool, len(graph))
	var order []int
	stack := []int{start}

	for len(stack) > 0 {
		v := stack[len(stack)-1]
		stack = stack[:len(stack)-1]

		if visited[v] {
			continue
		}
		visited[v] = true
		order = append(order, v)

		for i := len(graph[v]) - 1; i >= 0; i-- {
			u := graph[v][i]
			if !visited[u] {
				stack = append(stack, u)
			}
		}
	}
	return order
}

func main() {
	graph := [][]int{
		{1, 2},    // 0
		{0, 3, 4}, // 1
		{0, 3},    // 2
		{1, 2, 5}, // 3
		{1},       // 4
		{3},       // 5
	}

	visited := make([]bool, len(graph))
	var order []int
	dfs(graph, 0, visited, &order)
	fmt.Println("DFS recursive:", order)

	fmt.Println("DFS iterative:", dfsIterative(graph, 0))
}
