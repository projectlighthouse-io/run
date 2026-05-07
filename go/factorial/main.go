package main

import "fmt"

func factorialRecursive(n int) int {
	if n <= 1 {
		return 1
	}
	return n * factorialRecursive(n-1)
}

func factorialIterative(n int) int {
	result := 1
	for i := 2; i <= n; i++ {
		result *= i
	}
	return result
}

func main() {
	for _, n := range []int{0, 1, 5, 10, 20} {
		rec := factorialRecursive(n)
		iter := factorialIterative(n)
		fmt.Printf("%d! = %d (recursive) = %d (iterative)\n", n, rec, iter)
	}
}
