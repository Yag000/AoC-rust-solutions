use std::collections::HashMap;

use aoc_star::star;

fn get_pairs(input: &str) -> Vec<(&str, i32)> {
    let mut h: HashMap<&str, i32> = HashMap::new();
    input.lines().fold((), |_, v| {
        if let Some(n) = h.get(v) {
            h.insert(v, n + 1);
        } else {
            h.insert(v, 1);
        }
    });

    let pairs: Vec<(&str, i32)> = h.drain().collect();
    pairs
}

#[star(day = 1, part = 1, year = 2026)]
fn solve_part1(input: String) -> String {
    let mut pairs: Vec<(&str, i32)> = get_pairs(&input);
    pairs.sort_by(|(_, a), (_, b)| i32::cmp(b, a));
    let mut counter = 1;
    for (v, _) in pairs[0..3].iter() {
        counter = counter * (v.parse::<u32>().unwrap())
    }
    counter.to_string()
}

#[star(day = 1, part = 2, year = 2026)]
fn solve_part2(input: String) -> String {
    let mut pairs: Vec<(&str, i32)> = get_pairs(&input);
    pairs.sort_by(|(_, a), (_, b)| i32::cmp(a, b));
    let mut counter = 1;
    for (v, _) in pairs[0..3].iter() {
        counter = counter * (v.parse::<u32>().unwrap())
    }
    counter.to_string()
}
