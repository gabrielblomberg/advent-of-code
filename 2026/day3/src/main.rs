use std::ops::Add;
use std::ops::Sub;
use std::{collections::BTreeSet, fs};

const TREE: char = '#';

// Simple 2d vector

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Vec2i {
    x: i64,
    y: i64,
}

impl Vec2i {
    fn rotate_left(self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }

    fn rotate_right(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    fn manhattan(self) -> i64 {
        self.x + self.y
    }
}

impl Add for Vec2i {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vec2i {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

// Sparse map of trees.
type Map = BTreeSet<Vec2i>;

fn get_map(input: &str) -> Map {
    let lines: Vec<&str> = input.split('\n').filter(|l| !l.is_empty()).collect();

    let mut map = Map::new();

    for (y, line) in lines.iter().enumerate() {
        for (x, character) in line.chars().enumerate() {
            if character == TREE {
                map.insert(Vec2i {
                    x: x as i64,
                    y: y as i64,
                });
            }
        }
    }

    map
}

fn count_squares(map: &Map, orthogonal: bool) -> usize {
    let mut set = map.clone();
    let mut squares: BTreeSet<BTreeSet<Vec2i>> = BTreeSet::new();

    while !set.is_empty() {
        // Use this corner as a starting point to find other squares.
        // Pop because all squares for this corner will be captured.
        let corner1 = set.pop_first().unwrap();

        // All other trees could make a rotated square.
        for corner2 in set.iter().filter(|p| !orthogonal || p.x == corner1.x) {
            let delta = *corner2 - corner1;

            // The other two corners are equidistant from the first two corners.
            for rot in [delta.rotate_left(), delta.rotate_right()] {
                let corner3 = corner1 + rot;
                let corner4 = *corner2 + rot;

                if set.contains(&corner3) && set.contains(&corner4) {
                    squares.insert(BTreeSet::from([corner1, *corner2, corner3, corner4]));
                }
            }
        }
    }

    squares.len()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read file");
    let map = get_map(&input);
    println!(
        "{}, {}",
        count_squares(&map, true),
        count_squares(&map, false)
    );
}
