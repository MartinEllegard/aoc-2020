pub fn process(input: &str) -> String {
    let mut seen = [false; 2021];
    for n in input.lines().filter_map(|l| l.trim().parse::<usize>().ok()) {
        // Assumes all values are non-negative, so anything above 2020 cannot be part of a pair.
        if n > 2020 {
            continue;
        }
        if seen[2020 - n] {
            return ((n * (2020 - n)) as u64).to_string();
        }
        seen[n] = true;
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "514579");
    }
}
