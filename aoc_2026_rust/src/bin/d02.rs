use std::{fs::File, io::Read};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Waypoint {
    Red = 0,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn main() {
    let test1_program = parse_program("data/d02/test1.txt");
    let test2_program = parse_program("data/d02/test2.txt");
    let test3_program = parse_program("data/d02/test3.txt");
    let test4_program = parse_program("data/d02/test4.txt");
    let test5_program = parse_program("data/d02/test5.txt");
    let test6_program = parse_program("data/d02/test6.txt");
    let input_program = parse_program("data/d02/input.txt");

    println!("Part 1");
    println!("- Test1: {:?}", run_program_1(&test1_program));
    println!("- Test2: {:?}", run_program_1(&test2_program));
    println!("- Test3: {:?}", run_program_1(&test3_program));
    println!("- Input: {:?}", run_program_1(&input_program));

    println!("Part 2");
    println!("- Test4: {:?}", run_program_2(&test4_program));
    println!("- Test5: {:?}", run_program_2(&test5_program));
    println!("- Test6: {:?}", run_program_2(&test6_program));
    println!("- Input: {:?}", run_program_2(&input_program));
}

// Reads the input file and parses program waypoints in sequence
fn parse_program(file_path: &str) -> Vec<Waypoint> {
    let mut program = vec![];
    let mut file = File::open(file_path).expect("file open error");

    let mut buf = [0u8];
    while let Ok(()) = file.read_exact(&mut buf) {
        let wp = match buf[0] {
            b'r' => Waypoint::Red,
            b'o' => Waypoint::Orange,
            b'y' => Waypoint::Yellow,
            b'g' => Waypoint::Green,
            b'b' => Waypoint::Blue,
            b'v' => Waypoint::Violet,
            _ => continue,
        };
        program.push(wp);
    }

    program
}

// Calculates distance between two waypoints, assuming sequence: "roygbvroygbv..."
fn calc_dist(from: &Waypoint, to: &Waypoint) -> isize {
    let diff = (*to as isize) - (*from as isize);
    if diff <= 0 { diff + 6 } else { diff }
}

// Walks the waypoints specified in the program and returns the total distance
fn run_program_1(program: &[Waypoint]) -> isize {
    let mut current = &Waypoint::Red; // initial
    let mut total_dist = 0;

    for wp in program {
        total_dist += calc_dist(current, wp);
        current = wp;
    }

    total_dist
}

// Picks the farthest waypoint in the program every step and returns the total distance
fn run_program_2(program: &[Waypoint]) -> usize {
    let mut total_dist = program.len() * 6;
    let mut skips = 0;

    for wp in &[
        Waypoint::Yellow,
        Waypoint::Orange,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ] {
        if program.contains(wp) {
            total_dist -= 1 + skips;
            skips = 0;
        } else {
            skips += 1;
        }
    }
    total_dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist() {
        let dist = calc_dist(&Waypoint::Red, &Waypoint::Blue);
        assert_eq!(dist, 4);
    }

    #[test]
    fn wrapping_dist() {
        let dist = calc_dist(&Waypoint::Yellow, &Waypoint::Orange);
        assert_eq!(dist, 5);
    }
}
