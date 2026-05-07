package main

import "testing"

var sink int

func BenchmarkDLLTraverse(b *testing.B) {
	list := NewDoublyLinkedList()
	for i := 0; i < 100_000; i++ {
		list.InsertAtTail(i)
	}
	b.ResetTimer()
	for range b.N { // range-over-int requires Go 1.22+
		sum := 0
		current := list.head.Next
		for current != list.tail {
			sum += current.Value
			current = current.Next
		}
		sink = sum
	}
}

func BenchmarkSliceTraverse(b *testing.B) {
	data := make([]int, 100_000)
	for i := range data {
		data[i] = i
	}
	b.ResetTimer()
	for range b.N {
		sum := 0
		for _, v := range data {
			sum += v
		}
		sink = sum
	}
}
