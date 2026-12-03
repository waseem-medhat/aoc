use std::{collections::BTreeSet, fs};

fn main() {
    let test1_map = parse_map("data/d03/test1.txt");
    let test2_map = parse_map("data/d03/test2.txt");
    let test3_map = parse_map("data/d03/test3.txt");
    let test4_map = parse_map("data/d03/test4.txt");
    let test5_map = parse_map("data/d03/test5.txt");
    let test6_map = parse_map("data/d03/test6.txt");
    let input_map = parse_map("data/d03/input.txt");

    println!("Part 1");
    println!("- Test1: {}", run(&test1_map, false));
    println!("- Test2: {}", run(&test2_map, false));
    println!("- Test3: {}", run(&test3_map, false));
    println!("- Input: {}", run(&input_map, false));

    println!("\nPart 2");
    println!("- Test1: {}", run(&test1_map, true));
    println!("- Test4: {}", run(&test4_map, true));
    println!("- Test5: {}", run(&test5_map, true));
    println!("- Test6: {}", run(&test6_map, true));
    println!("- Input: {}", run(&input_map, true));
}

/// Parses the map from the input file
fn parse_map(file_path: &str) -> BTreeSet<(usize, usize)> {
    let mut map = BTreeSet::new();
    let file = fs::read_to_string(file_path).expect("file read error");
    for (line_idx, line) in file.lines().enumerate() {
        for (col_idx, ch) in line.bytes().enumerate() {
            if ch == b'#' {
                map.insert((line_idx, col_idx));
            }
        }
    }

    map
}

/// Counts all squares in the map
fn run(map: &BTreeSet<(usize, usize)>, include_rotated: bool) -> usize {
    let mut count = 0;
    for (line_idx, col_idx) in map {
        count += count_squares(map, *line_idx, *col_idx);
        if include_rotated {
            count += count_rotated_squares(map, *line_idx, *col_idx);
        }
    }
    count
}

/// Counts squares in which the given coordinate is the upper left corner
fn count_squares(map: &BTreeSet<(usize, usize)>, line_idx: usize, col_idx: usize) -> usize {
    // upper right (ur) candidates
    let ur_coords: Vec<&(usize, usize)> = map
        .iter()
        .filter(|(c_line_idx, c_col_idx)| *c_line_idx == line_idx && *c_col_idx > col_idx)
        .collect();

    if ur_coords.is_empty() {
        return 0;
    }

    // lower left (ll) candidates
    let ll_coords: Vec<&(usize, usize)> = map
        .iter()
        .filter(|(c_line_idx, c_col_idx)| *c_line_idx > line_idx && *c_col_idx == col_idx)
        .collect();

    if ll_coords.is_empty() {
        return 0;
    }

    let mut squares = 0;
    for (_ur_line_idx, ur_col_idx) in &ur_coords {
        for (ll_line_idx, _ll_col_idx) in &ll_coords {
            // reject pairs that don't have the same distance from the upper left corner
            if ur_col_idx - col_idx != ll_line_idx - line_idx {
                continue;
            }
            if map.contains(&(*ll_line_idx, *ur_col_idx)) {
                squares += 1;
            }
        }
    }

    squares
}

/// Counts rotated squares in which the given coordinate is the upper corner
fn count_rotated_squares(map: &BTreeSet<(usize, usize)>, line_idx: usize, col_idx: usize) -> usize {
    // right (r) candidates
    let r_coords: Vec<&(usize, usize)> = map
        .iter()
        .filter(|(c_line_idx, c_col_idx)| *c_line_idx > line_idx && *c_col_idx > col_idx)
        .collect();

    if r_coords.is_empty() {
        return 0;
    }

    // left (l) candidates
    let l_coords: Vec<&(usize, usize)> = map
        .iter()
        .filter(|(c_line_idx, c_col_idx)| *c_line_idx > line_idx && *c_col_idx < col_idx)
        .collect();

    if l_coords.is_empty() {
        return 0;
    }

    let mut squares = 0;
    for (r_line_idx, r_col_idx) in &r_coords {
        for (l_line_idx, l_col_idx) in &l_coords {
            // distances between r/l candidates and upper corner
            let ur_line_dist = r_line_idx - line_idx;
            let ur_col_dist = r_col_idx - col_idx;
            let ul_line_dist = l_line_idx - line_idx;
            let ul_col_dist = col_idx - l_col_idx;

            // reject pairs that don't have the same distance from the upper corner
            if ur_line_dist != ul_col_dist || ur_col_dist != ul_line_dist {
                continue;
            }
            if map.contains(&(r_line_idx + ur_col_dist, l_col_idx + ul_line_dist)) {
                squares += 1;
            }
        }
    }

    squares
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn map_parsing() {
        let parsed = parse_map("data/d03/test1.txt");
        let expect = BTreeSet::from([(0, 0), (0, 4), (4, 0), (4, 4)]);
        assert_eq!(parsed, expect);
    }

    #[test]
    fn coords_with_no_squares() {
        let map = parse_map("data/d03/test1.txt");
        assert_eq!(count_squares(&map, 4, 0), 0);
        assert_eq!(count_squares(&map, 0, 4), 0);
        assert_eq!(count_squares(&map, 4, 4), 0);
    }

    #[test]
    fn coords_with_squares() {
        let map = parse_map("data/d03/test1.txt");
        assert_eq!(count_squares(&map, 0, 0), 1);
    }

    #[test]
    fn coords_with_no_rotated_squares() {
        let map = parse_map("data/d03/test1.txt");
        assert_eq!(count_rotated_squares(&map, 4, 0), 0);
        assert_eq!(count_rotated_squares(&map, 0, 4), 0);
        assert_eq!(count_rotated_squares(&map, 4, 4), 0);
        assert_eq!(count_rotated_squares(&map, 0, 0), 0);
    }

    #[test]
    fn coords_with_rotated_squares() {
        let map = parse_map("data/d03/test4.txt");
        assert_eq!(count_rotated_squares(&map, 0, 4), 1);
    }
}
