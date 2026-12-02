use std::{cmp::Ordering, collections::HashMap};

fn count_sort_take_3(input: &str, count_orderer: impl Fn(i32, i32) -> Ordering) -> i64 {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    input
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .for_each(|n| *counts.entry(n).or_default() += 1);
    let mut count_vec: Vec<(i32, i32)> = counts.into_iter().collect();
    count_vec.select_nth_unstable_by(3, |&(_, c1), &(_, c2)| count_orderer(c1, c2));
    count_vec.iter().take(3).map(|(a, _)| *a as i64).product()
}

pub fn part_1(input: &str) -> i64 {
    count_sort_take_3(input, |a, b| b.cmp(&a))
}
pub fn part_2(input: &str) -> i64 {
    count_sort_take_3(input, |a, b| a.cmp(&b))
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
        assert_eq!(part_2(&input), 317759715);
    }
}
