use std::io::BufRead;

static NEEDED_VOVELS : &str = "aeiou";

fn vovels(s: &str) -> bool {
    s.chars().filter(|c| NEEDED_VOVELS.contains(*c)).count() >= 3
}

fn row(s: &str) -> bool {
    s.chars().zip(s.chars().skip(1)).any(|(a,b)| a == b)
}

static FORBIDEN_SUBSTRINGS : &[&str] = &["ab", "cd", "pq", "xy"];

fn forbiden(s: &str) -> bool {
    FORBIDEN_SUBSTRINGS.iter().all(|x| !s.contains(x))
}

fn is_nice_string(s: &str) -> bool {
    vovels(s) && row(s) && forbiden(s)
}

fn three(s: &str) -> bool {
    s.chars().zip(s.chars().skip(2)).any(|(a,b)| a == b)
}

fn pair(s: &str) -> bool {
    let v : Vec<char> = s.chars().collect();
    for w in v.windows(2) {
        let needle : String = w.iter().collect();
        if s.matches(&needle).count() > 1 {
            return true
        }
    }
    false
}

fn is_nice_string_b(s: &str) -> bool {
    three(s) && pair(s)
}

fn main() {
    let lines : Vec<String> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|s| s.unwrap()).collect();
    let nice = lines
        .iter()
        .filter(|s| is_nice_string(s))
        .count();
    println!("{}", nice);
    let nice_b = lines
        .iter()
        .filter(|s| is_nice_string_b(s))
        .count();
    println!("{}", nice_b);
}

#[test]
fn is_nice_string_test() {
    assert!(is_nice_string("ugknbfddgicrmopn"));
    assert!(is_nice_string("aaa"));
    assert!(!is_nice_string("jchzalrnumimnmhp"));
    assert!(!is_nice_string("haegwjzuvuyypxyu"));
    assert!(!is_nice_string("dvszwmarrgswjxmb"));
}
