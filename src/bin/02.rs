advent_of_code::solution!(2);

/*
PART 1
*/

pub fn part_one(input: &str) -> Option<usize> {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut position: usize = 0;
    let mut distance: usize = 0;

    for instruction in input.chars() {
        loop {
            position += 1;
            distance += 1;

            let current_color = colors[position % 6];

            if current_color == instruction {
                break;
            }
        }
    }
    Some(distance)
}

pub fn part_two(input: &str) -> Option<usize> {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let reverse_order = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut position: usize = 0;
    let mut distance: usize = 0;
    let mut chars: Vec<char> = input.chars().collect();

    chars.sort_by_key(|c| {
        reverse_order
            .iter()
            .position(|&p| p == *c)
            .unwrap_or(usize::MAX)
    });
    for instruction in chars {
        loop {
            position += 1;
            distance += 1;
            let current_color = colors[position % 6];
            if current_color == instruction {
                break;
            }
        }
    }
    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_1() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11));
    }
    #[test]
    fn test_part_one_2() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_3() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(35));
    }
    #[test]
    fn test_part_two_1() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(33));
    }
    #[test]
    fn test_part_two_2() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(55));
    }
    #[test]
    fn test_part_two_3() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(103));
    }
}
