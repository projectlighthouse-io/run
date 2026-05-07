package main

import "fmt"

func lowerBound(arr []int, target int) int {
	low, high := 0, len(arr)
	for low < high {
		mid := low + (high-low)/2
		if arr[mid] < target {
			low = mid + 1
		} else {
			high = mid
		}
	}
	return low
}

func upperBound(arr []int, target int) int {
	low, high := 0, len(arr)
	for low < high {
		mid := low + (high-low)/2
		if arr[mid] <= target {
			low = mid + 1
		} else {
			high = mid
		}
	}
	return low
}

func searchRange(arr []int, target int) (int, int) {
	lower := lowerBound(arr, target)
	if lower == len(arr) || arr[lower] != target {
		return -1, -1
	}
	upper := upperBound(arr, target)
	return lower, upper - 1
}

func countOccurrences(arr []int, target int) int {
	return upperBound(arr, target) - lowerBound(arr, target)
}

func rangeQuery(arr []int, a, b int) []int {
	start := lowerBound(arr, a)
	end := upperBound(arr, b)
	if start >= end {
		return []int{}
	}
	return arr[start:end]
}

func floor(arr []int, target int) int {
	pos := upperBound(arr, target) - 1
	if pos < 0 {
		return -1
	}
	return arr[pos]
}

func ceiling(arr []int, target int) int {
	pos := lowerBound(arr, target)
	if pos >= len(arr) {
		return -1
	}
	return arr[pos]
}

func main() {
	arr := []int{1, 2, 2, 2, 2, 3, 4, 5}

	fmt.Println("Lower bound of 2:", lowerBound(arr, 2)) // 1
	fmt.Println("Lower bound of 3:", lowerBound(arr, 3)) // 5
	fmt.Println("Lower bound of 0:", lowerBound(arr, 0)) // 0
	fmt.Println("Lower bound of 6:", lowerBound(arr, 6)) // 8

	fmt.Println("Upper bound of 2:", upperBound(arr, 2)) // 5
	fmt.Println("Upper bound of 3:", upperBound(arr, 3)) // 6
	fmt.Println("Upper bound of 0:", upperBound(arr, 0)) // 0
	fmt.Println("Upper bound of 5:", upperBound(arr, 5)) // 8

	first, last := searchRange(arr, 2)
	fmt.Printf("Range of 2: [%d, %d]\n", first, last) // [1, 4]
	fmt.Printf("Count of 2: %d\n", countOccurrences(arr, 2))

	first, last = searchRange(arr, 3)
	fmt.Printf("Range of 3: [%d, %d]\n", first, last) // [5, 5]
	fmt.Printf("Count of 3: %d\n", countOccurrences(arr, 3))

	first, last = searchRange(arr, 10)
	fmt.Printf("Range of 10: [%d, %d]\n", first, last) // [-1, -1]
	fmt.Printf("Count of 10: %d\n", countOccurrences(arr, 10))

	nums := []int{1, 2, 3, 4, 5, 6, 7, 8, 9, 10}
	fmt.Println(rangeQuery(nums, 3, 7)) // [3 4 5 6 7]

	sorted := []int{1, 3, 5, 7, 9}
	fmt.Println("Floor of 6:", floor(sorted, 6))     // 5
	fmt.Println("Ceiling of 6:", ceiling(sorted, 6)) // 7
	fmt.Println("Floor of 0:", floor(sorted, 0))     // -1
	fmt.Println("Ceiling of 10:", ceiling(sorted, 10)) // -1
}
