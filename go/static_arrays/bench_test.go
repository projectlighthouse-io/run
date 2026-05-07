package main

import "testing"

type Node struct {
	Value int
	Next  *Node
}

var sink int

func BenchmarkArraySum(b *testing.B) {
	data := make([]int, 1_000_000)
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

func BenchmarkLinkedListSum(b *testing.B) {
	var head *Node
	for i := 999_999; i >= 0; i-- {
		head = &Node{Value: i, Next: head}
	}
	b.ResetTimer()
	for range b.N {
		sum := 0
		for n := head; n != nil; n = n.Next {
			sum += n.Value
		}
		sink = sum
	}
}
