use std::{cmp::Reverse, collections::HashMap};

pub fn part_1(input: &str) -> i64 {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    input
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .for_each(|n| *counts.entry(n).or_default() += 1);
    let mut count_vec: Vec<(&i32, &i32)> = counts.iter().collect();
    count_vec.select_nth_unstable_by_key(3, |(_, b)| Reverse(*b));
    count_vec.iter().take(3).map(|(a, _)| **a as i64).product()
}
pub fn part_2(input: &str) -> i64 {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    input
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .for_each(|n| *counts.entry(n).or_default() += 1);
    let mut count_vec: Vec<(&i32, &i32)> = counts.iter().collect();
    count_vec.select_nth_unstable_by_key(3, |(_, b)| *b);
    count_vec.iter().take(3).map(|(a, _)| **a as i64).product()
}

#[cfg(test)]
mod tests {
    use crate::day01::*;
    use std::fs;
    #[test]
    fn example01_part1() {
        let input = fs::read_to_string("input/example01").unwrap();
        assert_eq!(part_1(&input), 186276);
    }
    #[test]
    fn day01_part1() {
        let input = fs::read_to_string("input/day01").unwrap();
        assert_eq!(part_1(&input), 51261734);
    }
    #[test]
    fn example01_part2() {
        let input = fs::read_to_string("input/example01").unwrap();
        assert_eq!(part_2(&input), 193050);
    }
    #[test]
    fn day01_part2() {
        let input = fs::read_to_string("input/day01").unwrap();
        assert_eq!(part_2(&input), 0);
    }
}
