use std::{collections::BTreeSet, fs};

fn main() {
    let test1_map = parse_map("data/d03/test1.txt");
    let test2_map = parse_map("data/d03/test2.txt");
    let test3_map = parse_map("data/d03/test3.txt");
    let input_map = parse_map("data/d03/input.txt");

    println!("Part 1");
    println!("- Test1: {}", run(&test1_map));
    println!("- Test2: {}", run(&test2_map));
    println!("- Test3: {}", run(&test3_map));
    println!("- Input: {}", run(&input_map));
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
fn run(map: &BTreeSet<(usize, usize)>) -> usize {
    let mut count = 0;
    for (line_idx, col_idx) in map {
        count += count_squares(map, *line_idx, *col_idx);
    }
    count
}

/// Counts squares in which the given coordinate is the upper left corner
fn count_squares(map: &BTreeSet<(usize, usize)>, line_idx: usize, col_idx: usize) -> usize {
    // upper right (ur) candidates
    let same_line_coords: Vec<&(usize, usize)> = map
        .iter()
        .filter(|(c_line_idx, c_col_idx)| *c_line_idx == line_idx && *c_col_idx > col_idx)
        .collect();

    if same_line_coords.is_empty() {
        return 0;
    }

    // lower left (ll) candidates
    let same_col_coords: Vec<&(usize, usize)> = map
        .iter()
        .filter(|(c_line_idx, c_col_idx)| *c_line_idx > line_idx && *c_col_idx == col_idx)
        .collect();

    if same_col_coords.is_empty() {
        return 0;
    }

    let mut squares = 0;
    for (_ur_line_idx, ur_col_idx) in &same_line_coords {
        for (ll_line_idx, _ll_col_idx) in &same_col_coords {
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
        let map1 = parse_map("data/d03/test1.txt");
        assert_eq!(count_squares(&map1, 0, 0), 1);
    }
}

