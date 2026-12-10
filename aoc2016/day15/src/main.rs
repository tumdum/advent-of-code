use std::io::stdin;

fn parse(s: &str) -> (usize, usize) {
    let s: Vec<&str> = s.strip_suffix(".").unwrap().split_whitespace().collect();
    let size = s[3].parse().unwrap();
    let offset = s.last().unwrap().parse().unwrap();
    (size, offset)
}

fn check(i: usize, checks: &[(i64, usize)]) -> bool {
    for (sub, modulo) in checks {
        if ((i as i64 - sub) as usize) % modulo != 0 {
            return false;
        }
    }
    true
}

fn solve(discs: Vec<(usize, usize)>) -> usize {
    let mut checks = vec![];
    for (i, d) in discs.iter().enumerate() {
        let dt = d.0 as i64 - d.1 as i64 - (i as i64 + 1);
        checks.push((dt, d.0));
    }

    let min = discs.iter().map(|d| d.0).max().unwrap();
    for i in min.. {
        if !check(i, &checks) {
            continue;
        }
        return i;
    }
    unreachable!()
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();
    let mut discs: Vec<(usize, usize)> = lines.into_iter().map(|s| parse(&s)).collect();

    println!("{}", solve(discs.clone()));

    discs.push((11, 0));
    println!("{}", solve(discs.clone()));
}
