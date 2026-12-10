use std::io::stdin;

fn in_memory_size(s: &str) -> usize {
    let l = s.len();
    let s: Vec<char> = s.chars().skip(1).take(l - 2).collect();
    let mut ret = 0;
    let mut is_in = false;
    let mut i = 0;
    loop {
        if i == s.len() {
            break;
        }
        let c = s[i];
        if is_in {
            if c == '\\' || c == '\"' {
                ret += 1;
                is_in = false;
            } else if c == 'x' {
                ret += 1;
                i += 2;
                is_in = false;
            }
        } else {
            if c == '\\' {
                is_in = true;
            } else {
                ret += 1;
            }
        }
        i += 1;
    }
    ret
}

fn encoded_size(s: &str) -> usize {
    let mut ret = 2;
    for c in s.chars() {
        if c == '"' {
            ret += 2;
        } else if c == '\\' {
            ret += 2;
        } else {
            ret += 1;
        }
    }
    ret
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();
    let total: usize = lines.iter().map(|s| s.len()).sum();
    let mem: usize = lines.iter().map(|s| in_memory_size(s)).sum();
    println!("{}", total - mem);
    let enc: usize = lines.iter().map(|s| encoded_size(s)).sum();
    println!("{}", enc - total);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_p1() {
        assert_eq!(0, in_memory_size(r#""""#));
        assert_eq!(3, in_memory_size(r#""abc""#));
        assert_eq!(7, in_memory_size(r#""aaa\"aaa""#));
        assert_eq!(7, in_memory_size(r#""aaa\\aaa""#));
        assert_eq!(1, in_memory_size(r#""\x27""#));
    }

    #[test]
    fn examples_p2() {
        assert_eq!(6, encoded_size(r#""""#));
        assert_eq!(9, encoded_size(r#""abc""#));
        assert_eq!(16, encoded_size(r#""aaa\"aaa""#));
        assert_eq!(11, encoded_size(r#""\x27""#));
    }
}
