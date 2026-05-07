package main

import (
	"cmp"
	"fmt"
)

func insertionSort[T cmp.Ordered](arr []T) {
	n := len(arr)
	for i := 1; i < n; i++ {
		key := arr[i]
		j := i - 1
		for j >= 0 && arr[j] > key {
			arr[j+1] = arr[j]
			j--
		}
		arr[j+1] = key
	}
}

func main() {
	ints := []int{5, 3, 8, 1, 4}
	insertionSort(ints)
	fmt.Println("Ints:", ints)

	floats := []float64{3.14, 1.41, 2.72, 1.73}
	insertionSort(floats)
	fmt.Println("Floats:", floats)

	strings := []string{"banana", "apple", "cherry"}
	insertionSort(strings)
	fmt.Println("Strings:", strings)
}
