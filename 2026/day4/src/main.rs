use std::fs;

const UNKNOWN: char = '?';

type Pattern = Vec<char>;

/// What is the length of the smallest pattern that repeats to make the barcode?
fn barcode_instructions(barcode: &str) -> String {
    let mut pattern: Pattern = Pattern::new();

    // Try and apply the pattern
    for c in barcode.chars() {
        pattern.push(c);

        let mut candidate = pattern.clone();

        if barcode
            .as_bytes()
            .chunks(pattern.len())
            .map(|chunk| std::str::from_utf8(chunk))
            .all(|substr| {
                for (instruction, c) in candidate.iter_mut().zip(substr.unwrap().chars()) {
                    if *instruction == c {
                        continue;
                    } else if *instruction == UNKNOWN {
                        *instruction = c;
                    } else if c != UNKNOWN {
                        return false;
                    }
                }
                true
            })
        {
            pattern = candidate;
            break;
        }
    }

    pattern.iter().collect()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read file");

    let barcodes: Vec<&str> = input
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|s| s.trim())
        .collect();

    let one_big_barcode: String = input.chars().filter(|c| !c.is_whitespace()).collect();

    let part1: usize = barcodes
        .iter()
        .map(|barcode| barcode_instructions(barcode).len())
        .sum();

    let part2: usize = barcode_instructions(&one_big_barcode).len();

    println!("{}, {}", part1, part2);

    assert!(part1 == 7924);
    assert!(part2 == 1872);
}
