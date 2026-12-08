use std::ops::Add;
advent_of_code::solution!(8);

fn char_at(seed: &[char], mut position: u64) -> char {
    let seed_length = seed.len() as u64;
    while position >= seed_length {
        let r = position - seed_length;
        let i = ((8 * r + 1).isqrt() - 1) / 2; // wiedermal die altbekannte mitternachtsformel
        let o = r - i * (i + 1) / 2;
        position = 2 * i - o;
    }
    seed[position as usize]
}

fn extend_vec(seed: Vec<char>, pw_start: usize, pw_length: usize) -> Option<String> {
    let start = pw_start as u64 - 1;
    Some(
        (start..start + pw_length as u64)
            .map(|p| char_at(&seed, p))
            .collect(),
    )

    /* // frekin slow bruteforce version may learn some dynamic programming
    let mut start = 0;
    let mut n = start + 1;
    let mut v = seed.clone();
    loop {
        let old_len = v.len();
        v.extend_from_within(start..start + n);
        v[old_len..].reverse();
        if v.len() >= pw_start + pw_length {
            break;
        }
        start += 1;
        n += 1;
    }
    if let Some(slice) = v.get((pw_start - 1)..pw_start + pw_length - 1) {
        return Some(slice.iter().collect());
    }
    None*/
}

pub fn part_one(input: &str) -> Option<String> {
    let mut lines = input.lines().map(|l| l.split_once(':').unwrap().1.trim());
    let seed = lines.next().unwrap().chars().collect();
    let password_start: usize = lines.next().unwrap().parse().unwrap();
    let password_length: usize = lines.next().unwrap().parse().unwrap();

    extend_vec(seed, password_start, password_length)
}

pub fn part_two(input: &str) -> Option<String> {
    let mut lines = input.lines().map(|l| l.split_once(':').unwrap().1.trim());
    let seed = lines.next().unwrap().chars().collect();
    let mut password_start: usize = lines.next().unwrap().parse().unwrap();
    password_start = password_start.add(100_000_000_000_000);
    let password_length: usize = lines.next().unwrap().parse().unwrap();

    extend_vec(seed, password_start, password_length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
