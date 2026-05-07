package main

import (
	"fmt"
	"sort"
)

func linearSearch(arr []int, target int) int {
	for i, val := range arr {
		if val == target {
			return i
		}
	}
	return -1
}

func binarySearch(arr []int, target int) int {
	low := 0
	high := len(arr) - 1

	for low <= high {
		mid := low + (high-low)/2

		if arr[mid] == target {
			return mid
		} else if arr[mid] < target {
			low = mid + 1
		} else {
			high = mid - 1
		}
	}

	return -1
}

func findFirst(arr []int, target int) int {
	low, high, result := 0, len(arr)-1, -1
	for low <= high {
		mid := low + (high-low)/2
		if arr[mid] == target {
			result = mid
			high = mid - 1
		} else if arr[mid] < target {
			low = mid + 1
		} else {
			high = mid - 1
		}
	}
	return result
}

func findLast(arr []int, target int) int {
	low, high, result := 0, len(arr)-1, -1
	for low <= high {
		mid := low + (high-low)/2
		if arr[mid] == target {
			result = mid
			low = mid + 1
		} else if arr[mid] < target {
			low = mid + 1
		} else {
			high = mid - 1
		}
	}
	return result
}

func countOccurrences(arr []int, target int) int {
	first := findFirst(arr, target)
	if first == -1 {
		return 0
	}
	last := findLast(arr, target)
	return last - first + 1
}

func main() {
	// linear search on unsorted
	arr := []int{64, 34, 25, 12, 22, 11, 90}
	fmt.Println(linearSearch(arr, 22))  // 4
	fmt.Println(linearSearch(arr, 100)) // -1

	// binary search on sorted
	sorted := []int{11, 12, 22, 25, 34, 64, 90}
	fmt.Println(binarySearch(sorted, 22))  // 2
	fmt.Println(binarySearch(sorted, 64))  // 5
	fmt.Println(binarySearch(sorted, 11))  // 0
	fmt.Println(binarySearch(sorted, 90))  // 6
	fmt.Println(binarySearch(sorted, 100)) // -1
	fmt.Println(binarySearch(sorted, 1))   // -1

	// sort.Search demo
	target := 22
	index := sort.Search(len(sorted), func(i int) bool {
		return sorted[i] >= target
	})
	if index < len(sorted) && sorted[index] == target {
		fmt.Printf("Found %d at index %d\n", target, index)
	} else {
		fmt.Printf("%d not found\n", target)
	}

	// find first / last / count
	dups := []int{1, 2, 2, 2, 2, 3, 4, 5}
	fmt.Printf("First 2 at index: %d\n", findFirst(dups, 2))
	fmt.Printf("Last 2 at index: %d\n", findLast(dups, 2))
	fmt.Printf("Count of 2s: %d\n", countOccurrences(dups, 2))
	fmt.Printf("Count of 6s: %d\n", countOccurrences(dups, 6))
}
