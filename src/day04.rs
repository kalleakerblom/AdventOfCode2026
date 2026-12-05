fn calc_inst_count(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();
    'outer: for ins_count in 1.. {
        let mut instructions: Vec<Option<u8>> = vec![None; ins_count];
        for chunk in barcode.chunks(ins_count) {
            for (ins, bar) in instructions.iter_mut().zip(chunk.iter()) {
                if *bar == b'?' || *ins == Some(*bar) {
                    continue;
                }
                if ins.is_none() {
                    *ins = Some(*bar) // lock in instruction
                } else {
                    continue 'outer; //instruction doesn't match barcode, try longer instruction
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
        let input = fs::read_to_string("input/example04_part2").unwrap();
        assert_eq!(part_2(&input), 16);
    }
    #[test]
    fn day04_part2() {
        let input = fs::read_to_string("input/day04").unwrap();
        assert_eq!(part_2(&input), 1605);
    }
}
