use std::{collections::HashMap, error::Error, fs};


#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Waypoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

const WAYPOINT_COUNT: usize = 6;

impl Waypoint {
    const ALL: [Waypoint; 6] = [Self::R, Self::O, Self::Y, Self::G, Self::B, Self::V];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_letter(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::R),
            'o' => Some(Self::O),
            'y' => Some(Self::Y),
            'g' => Some(Self::G),
            'b' => Some(Self::B),
            'v' => Some(Self::V),
            _ => None,
        }
    }

    fn priority(self) -> [Waypoint; 6] {
        let mut order = Self::ALL;
        order.rotate_left(self.index() + 1);
        order.reverse();
        order
    }
}

fn find_distance_to_waypoint(current: &Waypoint, next: &Waypoint) -> usize {
    let current_idx = current.index();
    let next_idx = next.index();
    if next_idx > current_idx {
        next_idx - current_idx
    } else {
        next_idx + (WAYPOINT_COUNT - current_idx)
    }
}

fn part_one(input: &str) -> usize {
    let mut total_dist: usize = 0;
    let mut current = Waypoint::R;
    for c in input.chars() {
        let next = Waypoint::from_letter(c).expect("Input must be a valid waypoint");
        total_dist += find_distance_to_waypoint(&current, &next);
        current = next;
    }
    total_dist
}

fn part_two(input: &str) -> usize {
    let mut total_instructions = input.len();
    let mut bag: HashMap<Waypoint, usize> = HashMap::new();
    for c in input.chars() {
        let count = bag
            .entry(Waypoint::from_letter(c).expect("Input must be a valid waypoint"))
            .or_insert(0);
        *count += 1;
    }

    let mut total_dist: usize = 0;
    let mut current = Waypoint::R;
    while total_instructions > 0 {
        let next = current
            .priority()
            .into_iter()
            .find(|w| bag.get(w).copied().unwrap_or(0) > 0);

        let Some(next) = next else {
            break;
        };

        bag.entry(next).and_modify(|n| *n -=1);
        total_dist += find_distance_to_waypoint(&current, &next);

        current = next;
        total_instructions -= 1;
    }

    total_dist
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day02.txt")?;

    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
obbvb";

    const EXAMPLE2: &str = "\
rybryb";

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE), 16);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(EXAMPLE2), 32);
    }
}