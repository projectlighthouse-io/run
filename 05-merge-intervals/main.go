package main

import (
	"container/heap"
	"fmt"
	"sort"
)

type Interval struct{ Start, End int }

type IntHeap []int

func (h IntHeap) Len() int            { return len(h) }
func (h IntHeap) Less(i, j int) bool  { return h[i] < h[j] }
func (h IntHeap) Swap(i, j int)       { h[i], h[j] = h[j], h[i] }
func (h *IntHeap) Push(x interface{}) { *h = append(*h, x.(int)) }
func (h *IntHeap) Pop() interface{} {
	old := *h
	n := len(old)
	x := old[n-1]
	*h = old[:n-1]
	return x
}

// BUGGY version from lesson
func minMeetingRoomsHeapBuggy(intervals []Interval) int {
	if len(intervals) == 0 {
		return 0
	}
	sort.Slice(intervals, func(i, j int) bool { return intervals[i].Start < intervals[j].Start })
	endHeap := &IntHeap{}
	heap.Init(endHeap)
	for _, iv := range intervals {
		for endHeap.Len() > 0 && (*endHeap)[0] <= iv.Start {
			heap.Pop(endHeap)
		}
		heap.Push(endHeap, iv.End)
	}
	return endHeap.Len()
}

// FIXED version
func minMeetingRoomsHeapFixed(intervals []Interval) int {
	if len(intervals) == 0 {
		return 0
	}
	sort.Slice(intervals, func(i, j int) bool { return intervals[i].Start < intervals[j].Start })
	endHeap := &IntHeap{}
	heap.Init(endHeap)
	maxRooms := 0
	for _, iv := range intervals {
		for endHeap.Len() > 0 && (*endHeap)[0] <= iv.Start {
			heap.Pop(endHeap)
		}
		heap.Push(endHeap, iv.End)
		if endHeap.Len() > maxRooms {
			maxRooms = endHeap.Len()
		}
	}
	return maxRooms
}

func main() {
	tests := [][]Interval{
		{{1, 100}, {2, 3}, {50, 60}, {200, 300}},
		{{1, 2}, {3, 4}, {5, 6}},
		{{0, 30}, {5, 10}, {15, 20}},
	}
	for _, t := range tests {
		fmt.Printf("input=%v buggy=%d fixed=%d\n", t, minMeetingRoomsHeapBuggy(append([]Interval{}, t...)), minMeetingRoomsHeapFixed(append([]Interval{}, t...)))
	}
}
