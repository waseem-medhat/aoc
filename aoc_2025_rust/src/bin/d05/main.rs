use std::{fs, ops::RangeInclusive};

struct Database {
    ranges: Vec<RangeInclusive<u64>>,
    ingredients: Vec<u64>,
}

fn main() {
    let test1 = fs::read_to_string("data/d05/test1.txt").unwrap();
    let input = fs::read_to_string("data/d05/input.txt").unwrap();

    println!("p1, test1: {}", solve(parse(&test1)));
    println!("p1, input: {}", solve(parse(&input)));

    // println!("p2, test1: {}", solve(&test1, 12));
    // println!("p2, input: {}", input_p2);
}

fn solve(db: Database) -> u64 {
    db.ingredients
        .iter()
        .filter(|ingredient| db.ranges.iter().any(|range| range.contains(ingredient)))
        .count() as u64
}

fn parse(input: &str) -> Database {
    let mut ranges = vec![];
    let mut ingredients = vec![];

    let mut parsing_ranges = true;
    for line in input.lines() {
        if line.is_empty() {
            parsing_ranges = false;
            continue;
        }

        if parsing_ranges {
            let (bound_1, bound_2) = line.split_once('-').expect("malformed line");
            ranges.push(RangeInclusive::new(
                bound_1.parse().expect("couldn't parse range bound"),
                bound_2.parse().expect("couldn't parse range bound"),
            ));
            continue;
        }

        ingredients.push(line.parse().expect("couldn't parse ingredient"));
    }

    Database {
        ranges,
        ingredients,
    }
}
