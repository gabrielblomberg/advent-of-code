use std::fs;

const WAYPOINTS: &str = "roygbv";
const WAYPOINT_PRIORITY: &str = "rvbgyo";

fn distance(program: &str) -> i64 {
    let mut index = 0;
    let mut distance = 0;

    'outer: for instruction in program.chars() {
        if !WAYPOINTS.contains(instruction) {
            continue;
        }

        for _ in 0..WAYPOINTS.len() {
            distance += 1;

            index += 1;
            if index == WAYPOINTS.len() {
                index = 0;
            }

            if WAYPOINTS.chars().nth(index).unwrap() == instruction {
                continue 'outer;
            }
        }

        panic!("waypoint not found");
    }

    distance
}

fn optimise(program: &str) -> String {
    let mut chars: Vec<char> = program.chars().collect();
    chars.sort_by(|a, b| {
        WAYPOINT_PRIORITY
            .find(*a)
            .unwrap()
            .cmp(&WAYPOINT_PRIORITY.find(*b).unwrap())
    });

    chars.iter().collect()
}

fn main() {
    let program = fs::read_to_string("input.txt").expect("could not read file");
    let program = program.trim();

    let part1 = distance(program);
    let part2 = distance(&optimise(program));

    println!("{}, {}", part1, part2);
}
