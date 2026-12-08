use std::collections::HashSet;
advent_of_code::solution!(4);

fn fits(chars: &[char], size: usize) -> bool {
    let mut slots: Vec<Option<char>> = vec![None; size];
    for (i, &c) in chars.iter().enumerate() {
        if c == '?' {
            continue;
        }
        match slots[i % size] {
            None => {
                slots[i] = Some(c);
            }
            Some(existing) => {
                if existing != c {
                    return false;
                }
            }
        }
    }
    true
}

pub fn part_one(input: &str) -> Option<String> {
    println!("{:?}", input);
    let input_chars: Vec<char> = input.chars().sort().collect();
    let possible_instructions: HashSet<char> = input.chars().filter(|&c| c != '?').collect();
    println!("{:?}", possible_instructions);
    // the minimum total instrauctions is the amount of posible instructions
    let min_total_instructions = possible_instructions.len();
    let fitting = fits()
    println!()
    // the minimum total instructions is the lowest distance of ? between set instructions
    println!("{:?}", min_total_instructions);
    // iterate through input and set repeating pattern
    // check each position for set or not set and build an initial instruction
    //let initial_instruction

    None
    // build from one instrution and up with testing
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
        let something = "ovyvo".to_string();
        assert_eq!(result, Some(something));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
