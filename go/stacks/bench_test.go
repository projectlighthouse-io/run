package main

import "testing"

func sumRecursive(n int) int {
	if n <= 0 {
		return 0
	}
	return n + sumRecursive(n-1)
}

func sumIterative(n int) int {
	total := 0
	for i := 1; i <= n; i++ {
		total += i
	}
	return total
}

var sink int

func BenchmarkSumRecursive(b *testing.B) {
	for range b.N {
		sink = sumRecursive(10_000)
	}
}

func BenchmarkSumIterative(b *testing.B) {
	for range b.N {
		sink = sumIterative(10_000)
	}
}
