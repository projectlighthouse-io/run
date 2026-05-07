package main

import "fmt"

func bucketSort(arr []float64) []float64 {
	n := len(arr)
	if n <= 1 {
		return arr
	}

	buckets := make([][]float64, n)
	for i := range buckets {
		buckets[i] = make([]float64, 0)
	}

	for _, val := range arr {
		index := int(val * float64(n))
		if index >= n {
			index = n - 1
		}
		buckets[index] = append(buckets[index], val)
	}

	for i := range buckets {
		insertionSort(buckets[i])
	}

	result := make([]float64, 0, n)
	for _, bucket := range buckets {
		result = append(result, bucket...)
	}

	return result
}

func insertionSort(arr []float64) {
	for i := 1; i < len(arr); i++ {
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
	arr := []float64{0.78, 0.17, 0.39, 0.26, 0.72, 0.94, 0.21, 0.12, 0.23, 0.68}
	fmt.Println("Before:", arr)

	sorted := bucketSort(arr)

	fmt.Println("After: ", sorted)
}
