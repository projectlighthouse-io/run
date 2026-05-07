package main

import "testing"

func BenchmarkAppendGrow(b *testing.B) {
	for range b.N {
		s := make([]int, 0)
		for j := range 100_000 {
			s = append(s, j)
		}
	}
}

func BenchmarkAppendPrealloc(b *testing.B) {
	for range b.N {
		s := make([]int, 0, 100_000)
		for j := range 100_000 {
			s = append(s, j)
		}
	}
}
