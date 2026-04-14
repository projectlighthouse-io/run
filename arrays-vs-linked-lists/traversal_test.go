package arrayslinked

import (
	"math/rand"
	"testing"
)

const M = 10_000_000

type TNode struct {
	Val  int
	Next *TNode
}

// Sink is a package-level variable written to inside the benchmark
// loops to keep the compiler from eliminating the work. Without it,
// the Go compiler can notice that `sum` has no observable effect and
// delete the loop entirely. This is the single most common Go
// benchmarking mistake.
var Sink int

func buildTSlice() []int {
	r := rand.New(rand.NewSource(1))
	xs := make([]int, M)
	for i := range xs {
		xs[i] = r.Int()
	}
	return xs
}

// buildTList allocates all nodes in a tight loop. Because Go's allocator
// places these nodes adjacent in memory, the traversal order matches the
// allocation order, and the prefetcher handles it almost as well as the
// slice. This is the linked list's best case — the one most microbenchmarks
// accidentally measure.
func buildTList() *TNode {
	r := rand.New(rand.NewSource(1))
	var head *TNode
	for i := 0; i < M; i++ {
		head = &TNode{Val: r.Int(), Next: head}
	}
	return head
}

// buildTListShuffled allocates M nodes, shuffles them, and then wires the
// .next pointers in the shuffled order. The nodes still live in whatever
// memory the allocator gave them — but now the traversal order jumps between
// them randomly, defeating the prefetcher. This models the realistic case
// where a long-running program's heap has been churned and the traversal
// order no longer matches the allocation order.
func buildTListShuffled() *TNode {
	r := rand.New(rand.NewSource(1))
	nodes := make([]*TNode, M)
	for i := 0; i < M; i++ {
		nodes[i] = &TNode{Val: r.Int()}
	}
	// shuffle the slice so nodes[i+1] is a random node, not the next
	// allocated one
	shuf := rand.New(rand.NewSource(2))
	shuf.Shuffle(M, func(i, j int) {
		nodes[i], nodes[j] = nodes[j], nodes[i]
	})
	// wire .next in shuffled order
	for i := 0; i < M-1; i++ {
		nodes[i].Next = nodes[i+1]
	}
	return nodes[0]
}

func BenchmarkSumSlice(b *testing.B) {
	xs := buildTSlice()
	b.ResetTimer()
	for b.Loop() {
		sum := 0
		for _, v := range xs {
			sum += v
		}
		Sink = sum
	}
}

func BenchmarkSumLinkedAdjacent(b *testing.B) {
	head := buildTList()
	b.ResetTimer()
	for b.Loop() {
		sum := 0
		for n := head; n != nil; n = n.Next {
			sum += n.Val
		}
		Sink = sum
	}
}

func BenchmarkSumLinkedShuffled(b *testing.B) {
	head := buildTListShuffled()
	b.ResetTimer()
	for b.Loop() {
		sum := 0
		for n := head; n != nil; n = n.Next {
			sum += n.Val
		}
		Sink = sum
	}
}
