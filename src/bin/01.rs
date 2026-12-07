use std::cmp::Reverse;
use std::collections::HashMap;
advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts: HashMap<String, u64> = HashMap::new();

    for line in input.lines() {
        *counts.entry(line.to_string()).or_insert(0) += 1;
    }

    let mut results: Vec<_> = counts.into_iter().collect();

    results.sort_by_key(|a| Reverse(a.1));

    let result: u64 = results
        .iter()
        .take(3)
        .map(|(line, _)| line.parse::<u64>().unwrap())
        .product();
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts: HashMap<String, u64> = HashMap::new();

    for line in input.lines() {
        *counts.entry(line.to_string()).or_insert(0) += 1;
    }
    let mut results: Vec<_> = counts.into_iter().collect();

    results.sort_by_key(|a| a.1);

    let result: u64 = results
        .iter()
        .take(3)
        .map(|(line, _)| line.parse::<u64>().unwrap())
        .product();

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276u64));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050u64));
    }
}
