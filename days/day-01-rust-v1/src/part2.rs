pub fn process(input: &str) -> String {
    let mut nums: Vec<i64> = input
        .lines()
        .filter_map(|l| l.trim().parse::<i64>().ok())
        .collect();
    nums.sort_unstable();

    for i in 0..nums.len() {
        let mut lo = i + 1;
        let mut hi = nums.len().saturating_sub(1);
        while lo < hi {
            let sum = nums[i] + nums[lo] + nums[hi];
            match sum.cmp(&2020) {
                std::cmp::Ordering::Equal => return (nums[i] * nums[lo] * nums[hi]).to_string(),
                std::cmp::Ordering::Less => lo += 1,
                std::cmp::Ordering::Greater => hi -= 1,
            }
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example2.txt");
        assert_eq!(process(input), "241861950");
    }
}
