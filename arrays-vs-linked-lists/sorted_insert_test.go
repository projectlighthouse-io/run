package arrayslinked

import (
	"math/rand"
	"slices"
	"testing"
)

const N = 100_000

type Node struct {
	Val  int
	Next *Node
}

// insertSlice inserts v into a sorted []int and returns the new slice.
// Uses the stdlib slices.Insert (Go 1.21+) which is the idiomatic
// modern form and handles the overlapping move internally.
func insertSlice(s []int, v int) []int {
	i, _ := slices.BinarySearch(s, v)
	return slices.Insert(s, i, v)
}

// insertLinked inserts v into a sorted singly-linked list.
// returns the (possibly new) head.
func insertLinked(head *Node, v int) *Node {
	n := &Node{Val: v}
	if head == nil || head.Val >= v {
		n.Next = head
		return n
	}
	cur := head
	for cur.Next != nil && cur.Next.Val < v {
		cur = cur.Next
	}
	n.Next = cur.Next
	cur.Next = n
	return head
}

// deterministic input so both benchmarks see the same numbers.
func makeInput() []int {
	r := rand.New(rand.NewSource(42))
	xs := make([]int, N)
	for i := range xs {
		xs[i] = r.Int()
	}
	return xs
}

func BenchmarkSortedInsertSlice(b *testing.B) {
	input := makeInput()
	b.ResetTimer()
	for b.Loop() {
		s := make([]int, 0, N)
		for _, v := range input {
			s = insertSlice(s, v)
		}
	}
}

func BenchmarkSortedInsertLinked(b *testing.B) {
	input := makeInput()
	b.ResetTimer()
	for b.Loop() {
		var head *Node
		for _, v := range input {
			head = insertLinked(head, v)
		}
	}
}
