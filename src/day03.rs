pub fn part_1(input: &str) -> i64 {
    let map: Vec<Vec<bool>> = input.lines().map(|l| l.chars().map(|c| c == '#').collect()).collect();
    let height = map.len();
    let width = map[0].len();
    let mut squares = 0;
    for y in 0..height {
        for x in 0..width {
            if !map[y][x] {
                continue;
            }
            for step in 1.. {
                if y + step >= height || x + step >= width {
                    break;
                }
                if map[y + step][x] && map[y][x + step] && map[y + step][x + step] {
                    squares += 1;
                }
            }
        }
    }
    squares
}
pub fn part_2(input: &str) -> i64 {
    // TODO: For each point A, look for another point B to the left & (possibly) down, make vector V then rotate V to find points C & D.
    // If A, B, C, D found we have a square (and we avoid counting same square multiple times via A->B only being left & optionally down) 
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::day03::*;
    use std::fs;
    #[test]
    fn example03_part1() {
        let input = fs::read_to_string("input/example03").unwrap();
        assert_eq!(part_1(&input), 2);
    }
    #[test]
    fn day03_part1() {
        let input = fs::read_to_string("input/day03").unwrap();
        assert_eq!(part_1(&input), 377d);
    }
    #[test]
    fn example03_part2() {
        let input = fs::read_to_string("input/example03").unwrap();
        assert_eq!(part_2(&input), 0);
    }
    #[test]
    fn day03_part2() {
        let input = fs::read_to_string("input/day03").unwrap();
        assert_eq!(part_2(&input), 0);
    }
}
