use std::{error::Error, fs};


fn build_grid(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn is_square(top_left: (usize, usize), top_right: (usize, usize), n_cols: usize, grid: &Vec<Vec<char>>) -> bool {
    let stride = top_right.1 - top_left.1;
    if top_left.0 + stride >= n_cols {
        return false
    }
    let bottom_left = ((top_left.0 + stride), top_left.1);
    let bottom_right = ((top_right.0 + stride), top_right.1);
    grid[top_left.0][top_left.1] == '#' && grid[top_right.0][top_right.1] == '#' && grid[bottom_left.0][bottom_left.1] == '#' && grid[bottom_right.0][bottom_right.1] == '#'
}


fn part_one(input: &str) -> u64 {
    // Build grid
    let grid = build_grid(input);

    // Get dimensions of input
    let n_rows = grid.len();
    let n_cols = grid[0].len();

    // Build squares
    // For each row
        // Get list of locations with trees
        // For each tree A in row
            // Build square with tree A in top left corner, subsequent tree in top right corner
            // If all corners have trees, add to total
    
    let mut total: u64 = 0;

    let mut pairs: Vec<((usize, usize), (usize, usize))> = Vec::new();

    for i in 0..grid.len() {
        let mut trees: Vec<usize> = Vec::new();
        for j in 0..grid[i].len() {
            if grid[i][j] == '#' {
                trees.push(j);
            }
        }
        for (x, a) in trees.iter().enumerate() {
            for b in &trees[x + 1..] {
                pairs.push(((i, *a), (i, *b)));
            }
        }
    }
    
    for pair in pairs {
        if is_square(pair.0, pair.1, n_cols, &grid) {
            total += 1;
        }
    }

    total
}

fn part_two(input: &str) -> u64 {
    todo!("Solve part two")
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day03.txt")?;

    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#..#
.##.
.##.
#..#";

    const EXAMPLE2: &str = "\
#####
#####
#####
#####
#####";

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE), 2);
    }

    #[test]
    fn part_one_example_2() {
        assert_eq!(part_one(EXAMPLE2), 30);
    }
}