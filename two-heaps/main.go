package main

import (
	"container/heap"
	"fmt"
)

type MaxHeap []int

func (h MaxHeap) Len() int           { return len(h) }
func (h MaxHeap) Less(i, j int) bool { return h[i] > h[j] }
func (h MaxHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *MaxHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *MaxHeap) Pop() any {
	old := *h
	n := len(old)
	x := old[n-1]
	*h = old[:n-1]
	return x
}

type MinHeap []int

func (h MinHeap) Len() int           { return len(h) }
func (h MinHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h MinHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *MinHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *MinHeap) Pop() any {
	old := *h
	n := len(old)
	x := old[n-1]
	*h = old[:n-1]
	return x
}

type MedianFinder struct {
	maxHeap  *MaxHeap       // smaller half
	minHeap  *MinHeap       // larger half
	deleted  map[int]int    // value -> pending deletions (lazy)
	maxCount int            // live elements logically in maxHeap
	minCount int            // live elements logically in minHeap
}

func NewMedianFinder() *MedianFinder {
	return &MedianFinder{
		maxHeap: &MaxHeap{},
		minHeap: &MinHeap{},
		deleted: map[int]int{},
	}
}

func (mf *MedianFinder) AddNum(num int) {
	if mf.maxCount == 0 || num <= (*mf.maxHeap)[0] {
		heap.Push(mf.maxHeap, num)
		mf.maxCount++
	} else {
		heap.Push(mf.minHeap, num)
		mf.minCount++
	}
	mf.rebalance()
}

func (mf *MedianFinder) Remove(num int) {
	mf.deleted[num]++
	if mf.maxCount > 0 && num <= (*mf.maxHeap)[0] {
		mf.maxCount--
		if num == (*mf.maxHeap)[0] {
			mf.pruneMax()
		}
	} else {
		mf.minCount--
		if mf.minCount >= 0 && len(*mf.minHeap) > 0 && num == (*mf.minHeap)[0] {
			mf.pruneMin()
		}
	}
	mf.rebalance()
}

func (mf *MedianFinder) pruneMax() {
	for len(*mf.maxHeap) > 0 {
		top := (*mf.maxHeap)[0]
		if mf.deleted[top] > 0 {
			mf.deleted[top]--
			heap.Pop(mf.maxHeap)
		} else {
			break
		}
	}
}

func (mf *MedianFinder) pruneMin() {
	for len(*mf.minHeap) > 0 {
		top := (*mf.minHeap)[0]
		if mf.deleted[top] > 0 {
			mf.deleted[top]--
			heap.Pop(mf.minHeap)
		} else {
			break
		}
	}
}

func (mf *MedianFinder) rebalance() {
	// maxHeap should hold equal or one more live element than minHeap
	for mf.maxCount > mf.minCount+1 {
		mf.pruneMax()
		heap.Push(mf.minHeap, heap.Pop(mf.maxHeap))
		mf.maxCount--
		mf.minCount++
	}
	for mf.maxCount < mf.minCount {
		mf.pruneMin()
		heap.Push(mf.maxHeap, heap.Pop(mf.minHeap))
		mf.minCount--
		mf.maxCount++
	}
	mf.pruneMax()
	mf.pruneMin()
}

func (mf *MedianFinder) FindMedian() float64 {
	mf.pruneMax()
	mf.pruneMin()
	if mf.maxCount > mf.minCount {
		return float64((*mf.maxHeap)[0])
	}
	return float64((*mf.maxHeap)[0])/2.0 + float64((*mf.minHeap)[0])/2.0
}

func slidingWindowMedian(nums []int, k int) []float64 {
	mf := NewMedianFinder()
	var result []float64
	for i := 0; i < len(nums); i++ {
		mf.AddNum(nums[i])
		if i >= k {
			mf.Remove(nums[i-k])
		}
		if i >= k-1 {
			result = append(result, mf.FindMedian())
		}
	}
	return result
}

func main() {
	fmt.Println(slidingWindowMedian([]int{1, 2, -1, 3, 5}, 2))
	fmt.Println(slidingWindowMedian([]int{1, 3, -1, -3, 5, 3, 6, 7}, 3))
	fmt.Println(slidingWindowMedian([]int{1, 2, 3, 4, 5, 6}, 4))
}
