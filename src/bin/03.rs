use std::collections::HashMap;
advent_of_code::solution!(3);

fn build_matrix(input: &str) -> Vec<Vec<u8>> {
    let matrix: Vec<Vec<u8>> = input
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
    matrix
}

fn count_squares(matrix: Vec<Vec<u8>>) -> u64 {
    let rows = matrix.len();
    let cols = matrix[0].len();

    let mut count = 0;

    for i in 0..rows {
        for j in 0..cols {
            if matrix[i][j] != 1 {
                continue;
            }

            for size in 2..=rows.min(cols) {
                let bottom = i + size - 1;
                let right = j + size - 1;

                if bottom >= rows || right >= cols {
                    break;
                }

                if matrix[i][right] == 1 && matrix[bottom][j] == 1 && matrix[bottom][right] == 1 {
                    count += 1;
                }
            }
        }
    }

    count
}
pub fn part_one(input: &str) -> Option<u64> {
    let matrix = build_matrix(input);
    let max_square = count_squares(matrix);
    Some(max_square)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(1));
    }
    #[test]
    fn test_part_one_two() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1));
    }
    #[test]
    fn test_part_one_three() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(1));
    }
    #[test]
    fn test_part_one_four() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(1));
    }
    #[test]
    fn test_part_one_five() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(2));
    }
    #[test]
    fn test_part_one_six() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(2));
    }
    #[test]
    fn test_part_one_seven() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(2));
    }
    #[test]
    fn test_part_one_eight() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(2));
    }
    #[test]
    fn test_part_one_nine() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 9,
        ));
        assert_eq!(result, Some(5));
    }
    #[test]
    fn test_part_one_ten() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 10,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, None);
    }
}
