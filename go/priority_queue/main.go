package main

import (
	"container/heap"
	"fmt"
)

type Item struct {
	Value    string
	Priority int
	index    int
}

type PQ []*Item

func (pq PQ) Len() int { return len(pq) }

func (pq PQ) Less(i, j int) bool {
	return pq[i].Priority < pq[j].Priority
}

func (pq PQ) Swap(i, j int) {
	pq[i], pq[j] = pq[j], pq[i]
	pq[i].index = i
	pq[j].index = j
}

func (pq *PQ) Push(x any) {
	item := x.(*Item)
	item.index = len(*pq)
	*pq = append(*pq, item)
}

func (pq *PQ) Pop() any {
	old := *pq
	n := len(old)
	item := old[n-1]
	old[n-1] = nil
	item.index = -1
	*pq = old[:n-1]
	return item
}

func main() {
	pq := &PQ{}
	heap.Init(pq)

	heap.Push(pq, &Item{Value: "low-priority task", Priority: 5})
	heap.Push(pq, &Item{Value: "critical alert", Priority: 1})
	heap.Push(pq, &Item{Value: "normal request", Priority: 3})

	for pq.Len() > 0 {
		item := heap.Pop(pq).(*Item)
		fmt.Printf("priority=%d value=%q\n", item.Priority, item.Value)
	}
}
