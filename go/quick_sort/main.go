package main

import (
	"cmp"
	"fmt"
	"math/rand"
)

func QuickSort[T cmp.Ordered](arr []T) {
	quickSortHelper(arr, 0, len(arr)-1)
}

func quickSortHelper[T cmp.Ordered](arr []T, low, high int) {
	if low < high {
		pivotIndex := randomizedPartition(arr, low, high)
		quickSortHelper(arr, low, pivotIndex-1)
		quickSortHelper(arr, pivotIndex+1, high)
	}
}

func randomizedPartition[T cmp.Ordered](arr []T, low, high int) int {
	randomIndex := low + rand.Intn(high-low+1)
	arr[randomIndex], arr[high] = arr[high], arr[randomIndex]
	return partition(arr, low, high)
}

func partition[T cmp.Ordered](arr []T, low, high int) int {
	pivot := arr[high]
	i := low

	for j := low; j < high; j++ {
		if arr[j] < pivot {
			arr[i], arr[j] = arr[j], arr[i]
			i++
		}
	}

	arr[i], arr[high] = arr[high], arr[i]
	return i
}

func main() {
	ints := []int{3, 8, 2, 5, 1, 4, 7, 6}
	QuickSort(ints)
	fmt.Println("Integers:", ints)

	floats := []float64{3.14, 1.41, 2.72, 1.73}
	QuickSort(floats)
	fmt.Println("Floats:  ", floats)

	strings := []string{"banana", "apple", "cherry", "date"}
	QuickSort(strings)
	fmt.Println("Strings: ", strings)
}
