package part2

import (
	"sort"
	"strconv"
	"strings"
)

func Process(input string) string {
	var nums []int
	for _, line := range strings.Split(input, "\n") {
		line = strings.TrimSpace(line)
		if line == "" {
			continue
		}
		n, err := strconv.Atoi(line)
		if err != nil {
			continue
		}
		nums = append(nums, n)
	}
	sort.Ints(nums)

	for i := 0; i < len(nums)-2; i++ {
		lo, hi := i+1, len(nums)-1
		for lo < hi {
			sum := nums[i] + nums[lo] + nums[hi]
			switch {
			case sum == 2020:
				return strconv.Itoa(nums[i] * nums[lo] * nums[hi])
			case sum < 2020:
				lo++
			default:
				hi--
			}
		}
	}
	return ""
}
