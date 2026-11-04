package part1

import (
	"strconv"
	"strings"
)

func Process(input string) string {
	seen := make(map[int]struct{})
	for _, line := range strings.Split(input, "\n") {
		line = strings.TrimSpace(line)
		if line == "" {
			continue
		}
		n, err := strconv.Atoi(line)
		if err != nil {
			continue
		}
		if _, ok := seen[2020-n]; ok {
			return strconv.Itoa(n * (2020 - n))
		}
		seen[n] = struct{}{}
	}
	return ""
}
