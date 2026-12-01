use std::{cmp::Reverse, collections::BinaryHeap, collections::HashMap, error::Error, fs};


fn part_one(input: &str) -> u64 {
    let mut counter: HashMap<u64, u64> = HashMap::new();
    const N: usize = 3;
    let mut heap = BinaryHeap::with_capacity(N + 1);

    for id in input.lines() {
        let count = counter.entry(id.parse().unwrap()).or_insert(0);
        *count += 1;
    }

    for (&id, &count) in &counter {
        heap.push(Reverse((count, id)));
        if heap.len() > N {
            heap.pop();
        }
    }

    let result: Vec<(u64, u64)> = heap
        .into_iter()
        .map(|Reverse((count, id))| (count, id))
        .collect();
    
    result
        .iter()
        .map(|(_, id)| id)
        .product()
}

fn part_two(input: &str) -> u64 {
    let mut counter: HashMap<u64, u64> = HashMap::new();
    const N: usize = 3;
    let mut heap = BinaryHeap::with_capacity(N + 1);

    for id in input.lines() {
        let count = counter.entry(id.parse().unwrap()).or_insert(0);
        *count += 1;
    }

    for (&id, &count) in &counter {
        heap.push((count, id));
        if heap.len() > N {
            heap.pop();
        }
    }
    
    heap
        .into_iter()
        .map(|(_, id)| id)
        .product()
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
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    #[test]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE), 186276);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(EXAMPLE), 193050);
    }
}