use aoc_star::star;

fn matches_wildcard(s: &str, pattern: &str) -> bool {
    if pattern.is_empty() {
        return false;
    }

    let mut cur = 0;
    let mut checker: Vec<char> = pattern.chars().collect();

    for c in s.chars() {
        if checker[cur] == '?' {
            if c != '?' {
                checker[cur] = c;
            }
        } else if c != checker[cur] && c != '?' {
            return false;
        }

        cur = (cur + 1) % checker.len();
    }

    true
}

fn find_pattern(l: &str) -> String {
    let possibilities = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut cur = String::new();
    while !matches_wildcard(l, &cur) {
        let c = l.chars().nth(cur.len()).unwrap();
        if c == '?' {
            for p in possibilities {
                let mut n = cur.clone();
                n.push(p);
                if matches_wildcard(l, &n) {
                    return n;
                }
            }
        }
        cur.push(c);
    }
    cur
}

#[star(day = 4, part = 1, year = 2026)]
fn solve_part1(input: String) -> String {
    input
        .lines()
        .fold(0, |acc, l| acc + find_pattern(l).len())
        .to_string()
}

#[star(day = 4, part = 2, year = 2026)]
fn solve_part2(input: String) -> String {
    let mut i = String::new();
    input.lines().for_each(|l| i.push_str(l.trim()));
    find_pattern(&i).len().to_string()
}
