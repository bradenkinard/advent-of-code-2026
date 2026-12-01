use std::{error::Error, fs};

fn part_one(input: &str) -> u64 {
    todo!("Solve part one")
}

fn part_two(input: &str) -> u64 {
    todo!("Solve part two")
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day01.txt")?;

    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
example input goes here
";
    #[test]
    #[ignore = "solution not implemented yet"]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE), 42);
    }
}