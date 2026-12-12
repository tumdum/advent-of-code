use std::io::BufRead;

fn mass_to_fuel(m: &usize) -> usize {
    (m / 3).saturating_sub(2)
}

fn mass_to_total_fuel(m: &usize) -> usize {
    if (*m == 0) {
        return 0;
    }
    let direct = mass_to_fuel(m);
    direct + mass_to_total_fuel(&direct)
}

#[test]
fn part2() {
    assert_eq!(2, mass_to_total_fuel(&14));
    assert_eq!(966, mass_to_total_fuel(&1969));
    assert_eq!(50346, mass_to_total_fuel(&100756));
}

fn main() {
    let parts : Vec<_> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|s| s.unwrap().parse::<usize>().unwrap())
        .collect();
    let part1 : usize = parts.iter().map(mass_to_fuel).sum();
    println!("{}", part1);
    let part2 : usize = parts.iter().map(mass_to_total_fuel).sum();
    println!("{}", part2);
}
