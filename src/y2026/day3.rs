        use aoc_star::star;

fn count_squares_from_point(t: &Vec<Vec<bool>>, x: usize, y: usize) -> u32 {
    if !t[x][y] {
        return 0;
    }

    (1..usize::min(t.len() - x, t.first().unwrap().len() - y)).fold(0, |counter, i| {
        if t[x + i][y] && t[x][y + i] && t[x + i][y + i] {
            counter + 1
        } else {
            counter
        }
    })
}
fn get_table(input: String) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|l| l.chars().map(|c| c == '#').collect())
        .collect()
}

#[star(day = 3, part = 1, year = 2026)]
fn solve_part1(input: String) -> String {
    let t = get_table(input);
    (0..t.len())
        .fold(0, |acc, x| {
            (0..t.first().unwrap().len())
                .fold(acc, |acc, y| acc + count_squares_from_point(&t, x, y))
        })
        .to_string()
}

#[star(day = 3, part = 2, year = 2026)]
fn solve_part2(input: String) -> String {
    String::new()
}
