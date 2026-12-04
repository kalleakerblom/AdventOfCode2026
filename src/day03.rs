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
    // For each point A, look for another point B to the left & (possibly) down, make vector V then rotate V to find points C & D.
    // If A, B, C, D found we have a square (and we avoid counting same square multiple times via A->B only being left & optionally down)
    let map: Vec<Vec<bool>> = input.lines().map(|l| l.chars().map(|c| c == '#').collect()).collect();
    let height = map.len();
    let width = map[0].len();
    let get_cell = |x: i32, y: i32| {
        if x < 0 || y < 0 {
            return None;
        }
        let x = x as usize;
        let y = y as usize;
        if x >= width || y >= height {
            return None;
        }
        Some(map[y][x])
    };
    let mut squares = 0;
    for y in 0..height {
        for x in 0..width {
            if !map[y][x] {
                continue;
            }
            for y2 in y..height {
                for x2 in x + 1..width {
                    if !map[y2][x2] {
                        continue;
                    }
                    let dx = (x2 - x) as i32;
                    let dy = (y2 - y) as i32;
                    let x3 = x2 as i32 - dy;
                    let y3 = y2 as i32 + dx;
                    if !matches!(get_cell(x3, y3), Some(true)) {
                        continue;
                    }
                    let x4 = x3 - dx;
                    let y4 = y3 - dy;
                    if !matches!(get_cell(x4, y4), Some(true)) {
                        continue;
                    }
                    squares += 1;
                }
            }
        }
    }
    squares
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
        assert_eq!(part_1(&input), 377);
    }
    #[test]
    fn example03_part2() {
        let input = fs::read_to_string("input/example03_part2").unwrap();
        assert_eq!(part_2(&input), 6);
    }
    #[test]
    fn example03_part2_1() {
        let input = fs::read_to_string("input/example03_part2_1").unwrap();
        assert_eq!(part_2(&input), 196);
    }
    #[test]
    fn day03_part2() {
        let input = fs::read_to_string("input/day03").unwrap();
        // 2461 too high
        assert_eq!(part_2(&input), 1773);
    }
}
