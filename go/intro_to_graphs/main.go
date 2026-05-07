package main

import "fmt"

func main() {
	// adjacency matrix for 4 vertices (A=0, B=1, C=2, D=3)
	matrix := [4][4]int{
		{0, 1, 1, 0}, // A connects to B, C
		{1, 0, 0, 1}, // B connects to A, D
		{1, 0, 0, 1}, // C connects to A, D
		{0, 1, 1, 0}, // D connects to B, C
	}

	// check if A and B are connected
	if matrix[0][1] == 1 {
		fmt.Println("A and B are connected")
	}

	// adjacency list using a map of slices
	graph := map[string][]string{
		"A": {"B", "C"},
		"B": {"A", "D"},
		"C": {"A", "D"},
		"D": {"B", "C"},
	}

	// get all neighbors of A
	fmt.Println("A's neighbors:", graph["A"]) // [B C]

	// check if A connects to B
	for _, neighbor := range graph["A"] {
		if neighbor == "B" {
			fmt.Println("A and B are connected")
			break
		}
	}

	// vertices labeled 0..3 (A=0, B=1, C=2, D=3)
	adj := make([][]int, 4)
	adj[0] = []int{1, 2}    // A -> B, C
	adj[1] = []int{0, 3}    // B -> A, D
	adj[2] = []int{0, 3}    // C -> A, D
	adj[3] = []int{1, 2}    // D -> B, C

	fmt.Println("Neighbors of vertex 0:", adj[0]) // [1 2]
}
