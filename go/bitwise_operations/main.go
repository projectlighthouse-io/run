package main

import "fmt"

type Feature uint32

const (
	FeatureDarkMode   Feature = 1 << 0
	FeatureBetaEditor Feature = 1 << 1
	FeatureNewAPI     Feature = 1 << 2
	FeatureAnalytics  Feature = 1 << 3
)

func hasFeature(userFlags, feature Feature) bool {
	return userFlags&feature != 0
}

func enableFeature(userFlags, feature Feature) Feature {
	return userFlags | feature
}

func disableFeature(userFlags, feature Feature) Feature {
	return userFlags &^ feature
}

func findSingle(nums []int) int {
	result := 0
	for _, n := range nums {
		result ^= n
	}
	return result
}

func isPowerOfTwo(x uint) bool {
	return x != 0 && (x&(x-1)) == 0
}

func main() {
	var flags uint8 = 0b00000000

	// set bits 0, 2, and 4
	flags |= (1 << 0) // flags = 00000001
	flags |= (1 << 2) // flags = 00000101
	flags |= (1 << 4) // flags = 00010101

	fmt.Printf("After setting:  %08b (%d)\n", flags, flags)

	// check if bit 2 is set
	if flags&(1<<2) != 0 {
		fmt.Println("Bit 2 is set")
	}

	// clear bit 2
	flags &^= (1 << 2) // Go's AND-NOT operator
	fmt.Printf("After clearing: %08b (%d)\n", flags, flags)

	// toggle bit 0
	flags ^= (1 << 0)
	fmt.Printf("After toggle:   %08b (%d)\n", flags, flags)

	fmt.Println(findSingle([]int{4, 1, 2, 1, 2})) // 4

	fmt.Println(isPowerOfTwo(64))  // true
	fmt.Println(isPowerOfTwo(96))  // false
	fmt.Println(isPowerOfTwo(0))   // false
}
