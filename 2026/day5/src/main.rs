use std::fs;

type Button = Box<dyn Fn(&mut String)>;
type Microwave = Vec<Button>;

fn get_microwave(input: &str) -> Microwave {
    let mut microwave: Microwave = Microwave::new();

    let index = 0;
    loop {
        let it = input.chars().skip(index);

        let left = it.clone().position(|c| c == '[');
        if left.is_none() {
            break;
        }

        let right = it.clone().position(|c| c == ']');
        if right.is_none() {
            panic!("invalid microwave")
        }

        let string = input.get(left.unwrap() + 1..right.unwrap()).unwrap();

        if string.starts_with('*') {}
        match string.unwrap() {
            "bksp" => microwave.push(Box::new(|s| {
                s.pop();
            })),
            _ => panic!("unknown type"),
        }
    }

    microwave
}

fn sum_microwave_permutations(microwave: &Microwave, n: i64) -> i64 {
    0
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read file");
    let microwave = get_microwave(&input);
    let part1 = sum_microwave_permutations(&microwave, 3);
    println!("{}", part1);
}
