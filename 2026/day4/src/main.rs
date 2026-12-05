use std::fs;

const UNKNOWN: char = '?';

#[derive(Clone, Copy)]
struct Instruction {
    c: char,
    placeholder: bool,
}

type Pattern = Vec<Instruction>;

fn fix_placeholders(pattern: &mut Pattern, string: &str) -> bool {
    for (instruction, c) in pattern.iter().zip(string.chars()) {
        if !instruction.placeholder && c != UNKNOWN && instruction.c != c {
            return false;
        }
    }

    for (instruction, c) in pattern.iter_mut().zip(string.chars()) {
        if c != UNKNOWN {
            instruction.c = c;
            instruction.placeholder = false;
        }
    }

    true
}

/// What is the length of the smallest pattern that repeats to make the barcode?
fn barcode_instructions(barcode: &str) -> String {
    let mut pattern: Pattern = Pattern::new();

    // Try and apply the pattern
    for c in barcode.chars() {
        pattern.push(Instruction {
            c,
            placeholder: c == UNKNOWN,
        });

        let mut candidate = pattern.clone();

        if barcode
            .as_bytes()
            .chunks(pattern.len())
            .map(|chunk| std::str::from_utf8(chunk))
            .all(|substr| fix_placeholders(&mut candidate, substr.unwrap()))
        {
            pattern = candidate;
            break;
        }
    }

    pattern.iter().map(|instruction| instruction.c).collect()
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
}
