advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
use std::collections::HashMap;
use std::fs;

const INPUT_FILE: &str =
    "/Users/janikruggle/Documents/rust-projects/aoc2026/aoc3/exampleinput2.txt";

fn main() {
    let contents = fs::read_to_string(INPUT_FILE);
    let matrix: Vec<Vec<u8>> = contents
        .unwrap()
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => 1,
                    '.' => 0,
                    _ => panic!("invalid char"),
                })
                .collect()
        })
        .collect();
    println!("{:?}", matrix);

    let positions: HashMap<usize, Vec<usize>> =
        matrix
            .iter()
            .enumerate()
            .fold(HashMap::new(), |mut acc, (row, cols)| {
                for (col, val) in cols.iter().enumerate() {
                    if *val == 1 {
                        acc.entry(row).or_default().push(col);
                    }
                }
                acc
            });

    for (row, columns) in &positions {
        println!("Row: {row}, Columns: {:?}", columns);
        for i in 0..columns.len() {
            for j in (i + 1)..columns.len() {
                println!("{i} {j}");
            }
        }
    }

    /*
    find top left find top right
    calculate abs_diff
    search for bottom left and right
    */
}
