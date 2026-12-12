use std::collections::HashSet;
use std::fs;

type Button = Box<dyn Fn(&String) -> String>;

type Microwave = Vec<Button>;

fn get_microwave(input: &str) -> Microwave {
    let mut microwave: Microwave = Microwave::new();
    let mut remaining = input;

    while let Some((_, after)) = remaining.split_once('[') {
        let (inside, rest) = after.split_once(']').expect("malformed button!");
        remaining = rest;

        let string = inside.to_string();

        if string == "oct" {
            microwave.push(Box::new(move |s| {
                if s.is_empty() {
                    "0".into()
                } else {
                    format!("{:o}", s.parse::<i64>().unwrap())
                }
            }));
            continue;
        }

        if string == "bksp" {
            microwave.push(Box::new(|s| {
                let mut str = s.clone();
                str.pop();
                if str.is_empty() { "0".into() } else { str }
            }));
            continue;
        }

        if string.contains("*") {
            let value: i64 = string.get(1..).unwrap().parse().unwrap();
            microwave.push(Box::new(move |s| {
                if s.is_empty() {
                    "0".into()
                } else {
                    (s.parse::<i64>().unwrap() * value).to_string()
                }
            }));
            continue;
        }

        if string.starts_with("/") {
            let value: i64 = string.get(1..).unwrap().parse().unwrap();
            microwave.push(Box::new(move |s| {
                if s.is_empty() {
                    "0".into()
                } else {
                    (s.parse::<i64>().unwrap() / value).to_string()
                }
            }));
            continue;
        }

        if string.contains("->") {
            let mut split = string.split("->");
            let left = split.next().unwrap().to_string();
            let right = split.next().unwrap().to_string();
            microwave.push(Box::new(move |s| {
                if s.is_empty() {
                    "0".into()
                } else {
                    s.replace(&left, &right)
                }
            }));
            continue;
        }

        if string.chars().all(|c| c.is_ascii_digit()) {
            let append = string.clone();
            microwave.push(Box::new(move |s| s.clone() + &*append));
            continue;
        }

        panic!("bad button!")
    }

    microwave
}

struct MicrowaveState {
    button_presses: usize,
    string: String,
}

fn part1(microwave: &Microwave) -> i64 {
    let string: String = "0".to_string();
    let mut numbers: HashSet<i64> = HashSet::new();
    for b1 in microwave.iter() {
        let s1 = b1(&string);
        for b2 in microwave.iter() {
            let s2 = b2(&s1);
            for b3 in microwave.iter() {
                let s3 = b3(&s2);
                if let Ok(n) = s3.parse::<i64>() {
                    numbers.insert(n);
                }
            }
        }
    }

    numbers.iter().sum()
}

fn part2(microwave: &Microwave) -> i64 {
    let mut numbers: HashSet<i64> = HashSet::new();
    let mut stack: Vec<MicrowaveState> = vec![MicrowaveState {
        button_presses: 0,
        string: "0".to_string(),
    }];

    while let Some(state) = stack.pop() {
        for button in microwave {
            let string = button(&state.string);
            if string.len() > 4 {
                continue;
            }

            let number = string.parse::<i64>().unwrap_or_default();
            if !numbers.contains(&number) {
                numbers.insert(number);
                stack.push(MicrowaveState {
                    button_presses: state.button_presses + 1,
                    string: string.clone(),
                });
            }
        }
    }

    numbers.iter().sum()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read file");
    let microwave = get_microwave(&input);
    let part1 = part1(&microwave);
    assert!(part1 == 24395);
    let part2 = part2(&microwave);
    println!("{}, {}", part1, part2);
}
