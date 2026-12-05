use std::fs;

fn main() {
    let input = fs::read_to_string("data/d04/input.txt").expect("file read error");
    let p1_sum = input.lines().map(min_instruction).sum::<usize>();
    println!("Part 1: {p1_sum}");

    let p2_min = min_instruction(&input.replace('\n', ""));
    println!("Part 2: {p2_min}");
}

/// Finds the the smallest instruction length that repeats across the barcode string
fn min_instruction(barcode: &str) -> usize {
    'outer: for instruction_len in 1..barcode.len() {
        let bytes: Vec<u8> = barcode.bytes().collect();
        let chunks: Vec<&[u8]> = bytes.chunks(instruction_len).collect();

        let mut acc_pattern = vec![b'?'; instruction_len];
        for chunk in chunks {
            if !match_instructions(&mut acc_pattern, chunk) {
                continue 'outer;
            }
        }

        // if the loop completed, the pattern fit the entire barcode
        return instruction_len;
    }
    barcode.len()
}

/// Attempts to match the two instructions, resolving '?' in the first instruction. Returns `true`
/// if the pattern fits
fn match_instructions(s1: &mut [u8], s2: &[u8]) -> bool {
    for i in 0..s2.len() {
        match (s1[i], s2[i]) {
            (b'?', c2) => s1[i] = c2,
            (_, b'?') => {}
            (c1, c2) if c1 == c2 => {}
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn matching() {
        let mut instruction_1 = *b"rgb";
        assert!(match_instructions(&mut instruction_1[..], b"rgb"));
        assert!(match_instructions(&mut instruction_1[..], b"r?b"));
        assert!(match_instructions(&mut instruction_1[..], b"r"));
        assert!(!match_instructions(&mut instruction_1[..], b"not"));

        let mut instruction_2 = *b"r?b";
        assert!(match_instructions(&mut instruction_2[..], b"rgb"));
        assert_eq!(instruction_2, [b'r', b'g', b'b']);
    }

    #[test]
    fn part_1_tests() {
        assert_eq!(min_instruction("rgbrgbrgbr"), 3);
        assert_eq!(min_instruction("?rv"), 2);
        assert_eq!(min_instruction("o??v???y"), 5);
        assert_eq!(min_instruction("??bg?v??"), 4);
        assert_eq!(min_instruction("??b?????"), 1);
        assert_eq!(min_instruction("???"), 1);
    }
}
