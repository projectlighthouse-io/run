package main

import (
	"container/heap"
	"fmt"
	"math"
)

type Edge struct {
	To     int
	Weight int
}

type Item struct {
	Vertex int
	Dist   int
}

type PQ []Item

func (pq PQ) Len() int            { return len(pq) }
func (pq PQ) Less(i, j int) bool  { return pq[i].Dist < pq[j].Dist }
func (pq PQ) Swap(i, j int)       { pq[i], pq[j] = pq[j], pq[i] }
func (pq *PQ) Push(x any)         { *pq = append(*pq, x.(Item)) }
func (pq *PQ) Pop() any {
	old := *pq
	n := len(old)
	item := old[n-1]
	*pq = old[:n-1]
	return item
}

func dijkstra(graph [][]Edge, src int) ([]int, []int) {
	n := len(graph)
	dist := make([]int, n)
	prev := make([]int, n)
	for i := range dist {
		dist[i] = math.MaxInt64
		prev[i] = -1
	}
	dist[src] = 0

	pq := &PQ{{Vertex: src, Dist: 0}}
	heap.Init(pq)

	for pq.Len() > 0 {
		curr := heap.Pop(pq).(Item)
		if curr.Dist > dist[curr.Vertex] {
			continue
		}

		for _, edge := range graph[curr.Vertex] {
			newDist := dist[curr.Vertex] + edge.Weight
			if newDist < dist[edge.To] {
				dist[edge.To] = newDist
				prev[edge.To] = curr.Vertex
				heap.Push(pq, Item{Vertex: edge.To, Dist: newDist})
			}
		}
	}
	return dist, prev
}

func main() {
	// A=0, B=1, C=2, D=3, E=4
	graph := [][]Edge{
		{{1, 4}, {2, 2}}, // A → B:4, C:2
		{{3, 3}},         // B → D:3
		{{1, 1}, {3, 5}}, // C → B:1, D:5
		{{4, 2}},         // D → E:2
		{},               // E
	}

	dist, prev := dijkstra(graph, 0)
	names := []string{"A", "B", "C", "D", "E"}
	for i, d := range dist {
		fmt.Printf("dist[%s] = %d (prev: %s)\n", names[i], d,
			func() string {
				if prev[i] >= 0 {
					return names[prev[i]]
				}
				return "-"
			}())
	}
}
