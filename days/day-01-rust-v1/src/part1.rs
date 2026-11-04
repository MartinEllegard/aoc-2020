use std::collections::HashSet;

pub fn process(input: &str) -> String {
    let mut seen: HashSet<i64> = HashSet::new();
    for n in input.lines().filter_map(|l| l.trim().parse::<i64>().ok()) {
        if seen.contains(&(2020 - n)) {
            return (n * (2020 - n)).to_string();
        }
        seen.insert(n);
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
