package main

import (
	"math/rand"
	"sort"
	"testing"
)

func brute(nums []int, k int) []float64 {
	var res []float64
	for i := 0; i+k <= len(nums); i++ {
		w := append([]int(nil), nums[i:i+k]...)
		sort.Ints(w)
		if k%2 == 1 {
			res = append(res, float64(w[k/2]))
		} else {
			res = append(res, float64(w[k/2-1])/2.0+float64(w[k/2])/2.0)
		}
	}
	return res
}

func TestStress(t *testing.T) {
	for trial := 0; trial < 5000; trial++ {
		n := rand.Intn(20) + 1
		k := rand.Intn(n) + 1
		nums := make([]int, n)
		for i := range nums {
			nums[i] = rand.Intn(20) - 10
		}
		got := slidingWindowMedian(nums, k)
		want := brute(nums, k)
		if len(got) != len(want) {
			t.Fatalf("len mismatch nums=%v k=%d got=%v want=%v", nums, k, got, want)
		}
		for i := range got {
			if got[i] != want[i] {
				t.Fatalf("mismatch nums=%v k=%d at %d got=%v want=%v", nums, k, i, got[i], want[i])
			}
		}
	}
}
