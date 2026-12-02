use std::collections::HashMap;

pub fn part_1(input: &str) -> i32 {
    let char_map: HashMap<char, i32> = "roygbv".char_indices().map(|(i, c)| (c, i as i32)).collect();
    let mut current = 'r';
    let mut distance = 0;
    for next in input.chars() {
        if next == current {
            distance += 6;
        } else {
            let d = (char_map[&next] - char_map[&current]).rem_euclid(6);
            distance += d
        }
        current = next
    }
    distance
}
pub fn part_2(input: &str) -> usize {
    let chars: Vec<char> = "roygbv".chars().collect();
    let mut curr_pos = 0;
    let mut instructions: HashMap<char, i32> = HashMap::new();
    for c in input.chars() {
        *instructions.entry(c).or_default() += 1;
    }
    let mut distance = 0;
    'outer: loop {
        let mut step: usize = 6;
        while step != 0 {
            let next_pos = (curr_pos + step).rem_euclid(6);
            let next_ch = chars[next_pos];
            let inst_store = instructions.get_mut(&next_ch);
            if let Some(store) = inst_store
                && *store != 0
            {
                // best instruction found, update instruction count and position, proceed with new step
                distance += step;
                *store -= 1;
                curr_pos = next_pos;
                continue 'outer;
            }
            step -= 1;
        }
        // if reached here we are out of instructions to use
        break;
    }
    distance
}

#[cfg(test)]
mod tests {
    use crate::day02::*;
    use std::fs;
    #[test]
    fn example02_part1() {
        let input = "vbgyor";
        assert_eq!(part_1(input), 30);
    }
    #[test]
    fn day02_part1() {
        let input = fs::read_to_string("input/day02").unwrap();
        assert_eq!(part_1(&input), 3492);
    }
    #[test]
    fn example02_part2() {
        let input = "rybryb";
        assert_eq!(part_2(input), 32);
    }
    #[test]
    fn example02_part2_1() {
        let input = "groovyyoyo";
        assert_eq!(part_2(input), 55);
    }
    #[test]
    fn day02_part2() {
        let input = fs::read_to_string("input/day02").unwrap();
        assert_eq!(part_2(&input), 5749);
    }
}
