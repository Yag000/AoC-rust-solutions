use std::{collections::HashMap, str::FromStr};

use aoc_star::star;
use enum_stringify::EnumStringify;

#[derive(EnumStringify, Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Colors {
    #[enum_stringify(rename = "r")]
    Red,
    #[enum_stringify(rename = "o")]
    Orange,
    #[enum_stringify(rename = "y")]
    Yellow,
    #[enum_stringify(rename = "g")]
    Green,
    #[enum_stringify(rename = "b")]
    Blue,
    #[enum_stringify(rename = "v")]
    Violet,
}
use Colors::*;

impl Colors {
    fn to_int(&self) -> i32 {
        match self {
            Red => 0,
            Orange => 1,
            Yellow => 2,
            Green => 3,
            Blue => 4,
            Violet => 5,
        }
    }

    fn distance(&self, other: &Self) -> i32 {
        if *self == *other {
            6
        } else {
            let i1 = self.to_int();
            let i2 = other.to_int();
            if i1 < i2 {
                (i1 - i2).abs()
            } else {
                6 - i1 + i2
            }
        }
    }
}

#[star(day = 2, part = 1, year = 2026)]
fn solve_part1(input: String) -> String {
    input
        .trim()
        .chars()
        .fold((0, Red), |(counter, last), c| {
            let sc: Colors = Colors::from_str(c.to_string().as_str()).unwrap();
            let distance = last.distance(&sc);
            (counter + distance, sc)
        })
        .0
        .to_string()
}

#[star(day = 2, part = 2, year = 2026)]
fn solve_part2(input: String) -> String {
    let mut h = HashMap::new();
    input.trim().chars().fold((), |(), c| {
        let sc: Colors = Colors::from_str(c.to_string().as_str()).unwrap();
        if let Some(n) = h.get(&sc) {
            h.insert(sc, n + 1);
        } else {
            h.insert(sc, 1);
        }
    });

    let mut cur = Red;
    let mut count = 0;
    while !h.is_empty() {
        let mut best = h.keys().nth(0).unwrap().clone();
        for c in h.keys() {
            if cur.distance(c) > cur.distance(&best) {
                best = c.clone()
            }
        }
        count += cur.distance(&best) + 6 * (h.get(&best).unwrap() - 1);
        h.remove(&best);
        cur = best;
    }
    count.to_string()
}
