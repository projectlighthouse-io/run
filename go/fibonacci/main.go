package main

import (
	"fmt"
	"time"
)

func fibNaive(n int) int {
	if n <= 1 {
		return n
	}
	return fibNaive(n-1) + fibNaive(n-2)
}

func fibMemo(n int) int {
	memo := make(map[int]int)
	var fib func(int) int
	fib = func(k int) int {
		if val, exists := memo[k]; exists {
			return val
		}
		if k <= 1 {
			return k
		}
		result := fib(k-1) + fib(k-2)
		memo[k] = result
		return result
	}
	return fib(n)
}

func fibIterative(n int) int {
	if n <= 1 {
		return n
	}
	prev2, prev1 := 0, 1
	for i := 2; i <= n; i++ {
		prev2, prev1 = prev1, prev1+prev2
	}
	return prev1
}

func benchmark(name string, f func(int) int, n int) {
	start := time.Now()
	result := f(n)
	elapsed := time.Since(start)
	fmt.Printf("%s(%d) = %d, time = %v\n", name, n, result, elapsed)
}

func main() {
	n := 40

	fmt.Println("=== Comparing approaches for n =", n, "===")
	fmt.Println()

	benchmark("fibNaive", fibNaive, n)
	benchmark("fibMemo", fibMemo, n)
	benchmark("fibIterative", fibIterative, n)

	fmt.Println()
	fmt.Println("=== Large values (only optimized versions) ===")
	fmt.Println()

	for _, n := range []int{50, 100} {
		benchmark("fibMemo", fibMemo, n)
		benchmark("fibIterative", fibIterative, n)
		fmt.Println()
	}
}
