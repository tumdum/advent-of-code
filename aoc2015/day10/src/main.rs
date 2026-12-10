use std::io::stdin;

fn main() {
    let input = stdin().lines().next().unwrap();
    let n40 = step_n(&to_digits(&input.unwrap()), 40);
    println!("{}", n40.len());
    let n50 = step_n(&n40, 10);
    println!("{}", n50.len());
}

fn to_digits(s: &str) -> Vec<usize> {
    s.chars().map(|c| c as usize - '0' as usize).collect()
}

fn step_n(s: &[usize], n: usize) -> Vec<usize> {
    let mut current = s.to_vec();
    for _ in 0..n {
        current = step(&current);
    }
    current
}

fn step(s: &[usize]) -> Vec<usize> {
    let mut ret = vec![];
    let mut last = None;
    let mut count = 0;
    for c in s {
        if let Some(l) = last {
            if Some(c) == last {
                count += 1;
            } else {
                ret.push((count, *l));
                last = Some(c);
                count = 1;
            }
        } else {
            last = Some(c);
            count = 1;
        }
    }

    ret.push((count, *last.unwrap()));

    ret.into_iter().flat_map(|(a, b)| [a, b]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split() {
        assert_eq!(step(&to_digits("1")), vec![1, 1]);
        assert_eq!(step(&to_digits("11")), vec![2, 1]);
        assert_eq!(step(&to_digits("21")), vec![1, 2, 1, 1]);
        assert_eq!(step(&to_digits("1211")), vec![1, 1, 1, 2, 2, 1]);
        assert_eq!(step(&to_digits("111221")), vec![3, 1, 2, 2, 1, 1]);
        assert_eq!(step(&to_digits("312211")), vec![1, 3, 1, 1, 2, 2, 2, 1])
    }
}
