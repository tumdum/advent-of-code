fn main() {
    let input = "11100010111110100";
    println!("{}", fill_disk(input, 272));
    println!("{}", fill_disk(input, 35651584));
}

fn next(a: &str) -> String {
    let mut b: Vec<char> = a
        .chars()
        .map(|c| match c {
            '0' => '1',
            '1' => '0',
            _ => unreachable!(),
        })
        .collect();
    b.reverse();
    a.chars().chain(['0']).chain(b.into_iter()).collect()
}

fn cksum1(s: &[char]) -> Vec<char> {
    s.chunks(2)
        .map(|c| if c[0] == c[1] { '1' } else { '0' })
        .collect()
}

fn cksum(s: &str) -> String {
    let mut s: Vec<char> = s.chars().collect();
    loop {
        let c = cksum1(&s);
        if c.len() % 2 == 1 {
            return c.into_iter().collect();
        }
        s = c;
    }
}

fn fill_disk(init: &str, size: usize) -> String {
    let mut c = init.to_owned();
    while c.len() < size {
        c = next(&c);
    }
    let c: String = c.chars().take(size).collect();
    cksum(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next() {
        assert_eq!("100", next("1"));
        assert_eq!("001", next("0"));
        assert_eq!("11111000000", next("11111"));
        assert_eq!("1111000010100101011110000", next("111100001010"));
    }

    #[test]
    fn test_cksum() {
        assert_eq!("100", cksum("110010110100"));
    }

    #[test]
    fn test_fill_disk() {
        assert_eq!("01100", fill_disk("10000", 20));
    }
}
