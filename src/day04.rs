fn calc_inst_count(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();
    'outer: for ins_count in 1.. {
        let mut instructions = vec![None; ins_count];
        for chunk in barcode.chunks(ins_count) {
            for i in 0..chunk.len() {
                if chunk[i] == b'?' {
                    continue;
                }
                if let Some(ins) = instructions[i] {
                    if ins != chunk[i] {
                        continue 'outer; //doesn't match barcode, try longer instruction
                    }
                } else {
                    instructions[i] = Some(chunk[i]);
                }
            }
        }
        return ins_count;
    }
    panic!("Should never reach!")
}

pub fn part_1(input: &str) -> usize {
    input.lines().map(calc_inst_count).sum()
}

pub fn part_2(input: &str) -> usize {
    let long_bar: String = input.lines().collect();
    calc_inst_count(&long_bar)
}

#[cfg(test)]
mod tests {
    use crate::day04::*;
    use std::fs;
    #[test]
    fn example04_part1() {
        let input = fs::read_to_string("input/example04").unwrap();
        assert_eq!(part_1(&input), 16);
    }
    #[test]
    fn day04_part1() {
        let input = fs::read_to_string("input/day04").unwrap();
        assert_eq!(part_1(&input), 8029);
    }
    #[test]
    fn example04_part2() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(part_2(input), 16);
    }
    #[test]
    fn day04_part2() {
        let input = fs::read_to_string("input/day04").unwrap();
        assert_eq!(part_2(&input), 1605);
    }
}
