use std::{
    collections::HashSet,
    fmt::{Debug, Display},
    io::stdin,
};

#[derive(PartialEq, Eq)]
struct Password(Vec<u8>);

impl Display for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s: String = self.0.iter().map(|b| *b as char).collect();
        f.write_str(&s)
    }
}

impl Debug for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = format!("{}", self);
        f.debug_tuple("Password").field(&s).finish()
    }
}

impl Password {
    fn new(s: &str) -> Self {
        Self(s.bytes().collect())
    }

    fn inc(&mut self) {
        let l = self.0.len();
        inc(&mut self.0, l - 1)
    }

    fn next_valid(&mut self) {
        loop {
            self.inc();
            if is_valid(&self.0) {
                return;
            }
        }
    }
}

fn inc(cs: &mut Vec<u8>, mut start: usize) {
    loop {
        if cs[start] != b'z' {
            cs[start] += 1;
            return;
        }
        cs[start] = b'a';
        if start > 0 {
            start -= 1;
        } else {
            unreachable!()
        }
    }
}

fn is_valid(b: &[u8]) -> bool {
    if !b.windows(3).any(|w| w[0] + 1 == w[1] && w[1] + 1 == w[2]) {
        return false;
    }
    if b.iter().any(|b| b"iol".contains(b)) {
        return false;
    }
    let mut r3: Vec<(u8, u8)> = b
        .windows(2)
        .filter(|w| w[0] == w[1])
        .map(|w| (w[0], w[1]))
        .collect();
    r3.sort_unstable();
    r3.dedup();

    r3.len() > 1
}

fn main() {
    let input: String = stdin().lines().next().unwrap().unwrap();
    let mut p = Password::new(&input);
    p.next_valid();
    println!("{p}");
    p.next_valid();
    println!("{p}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let mut p = Password::new("xx");
        p.inc();
        assert_eq!(p, Password::new("xy"));
        p.inc();
        assert_eq!(p, Password::new("xz"));
        p.inc();
        assert_eq!(p, Password::new("ya"));
    }

    #[test]
    fn test_is_valid() {
        assert!(is_valid(b"abcdffaa"));
        assert!(is_valid(b"ghjaabcc"));

        assert!(!is_valid(b"hijklmmn"));
        assert!(!is_valid(b"abbceffg"));
        assert!(!is_valid(b"abbcegjk"));
    }

    #[test]
    fn test_next() {
        let mut p = Password::new("abcdefgh");
        p.next_valid();
        assert_eq!(p, Password::new("abcdffaa"));

        let mut p = Password::new("ghijklmn");
        p.next_valid();
        assert_eq!(p, Password::new("ghjaabcc"));
    }
}
