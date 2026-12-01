use std::fs;

fn main() {
    let mut test1_ids = parse_ids("data/d01/test1.txt");
    let mut counts = count_ids(&mut test1_ids);
    let test1_products = mult_ids(&mut counts);
    println!("Test1 - most common:  {}", test1_products.1);
    println!("      - least common: {}", test1_products.0);

    let mut input_ids = parse_ids("data/d01/input.txt");
    let mut counts = count_ids(&mut input_ids);
    let input_products = mult_ids(&mut counts);
    println!("Input - most common:  {}", input_products.1);
    println!("      - least common: {}", input_products.0);
}

/// Reads the input file and splits ID lines
fn parse_ids(file_path: &str) -> Vec<String> {
    fs::read_to_string(file_path)
        .expect("file read error")
        .trim()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Counts IDs in tuples of (ID, count)
fn count_ids(ids: &mut [String]) -> Vec<(&str, usize)> {
    ids.sort();
    ids.chunk_by(|a, b| a == b)
        .map(|chunk| (chunk[0].as_str(), chunk.len()))
        .collect()
}

/// Multiplies the 3 most common and least common IDs
fn mult_ids(counts: &mut [(&str, usize)]) -> (u32, u32) {
    counts.sort_by_key(|tuple| tuple.1);

    let small_product = counts[0..3]
        .iter()
        .map(|tuple| tuple.0.parse::<u32>().expect("id must be a u32"))
        .product();

    let large_product = counts[counts.len() - 3..counts.len()]
        .iter()
        .map(|tuple| tuple.0.parse::<u32>().expect("id must be a u32"))
        .product();

    (small_product, large_product)
}
