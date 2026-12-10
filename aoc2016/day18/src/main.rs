fn next_row(row: &[u8]) -> Vec<u8> {
    let mut ret = vec![];
    for i in 0..row.len() {
        let l = if i == 0 {
            &b'.'
        } else {
            row.get(i - 1).unwrap()
        };
        let c = row.get(i).unwrap();
        let r = row.get(i + 1).unwrap_or(&b'.');
        if should_be_trap(*l, *c, *r) {
            ret.push(b'^');
        } else {
            ret.push(b'.');
        }
    }
    ret
}

fn rows(start: &[u8], n: usize) -> Vec<Vec<u8>> {
    let mut ret = vec![start.to_vec()];
    for i in 1..n {
        let next = next_row(ret.last().unwrap());
        ret.push(next);
    }
    ret
}

fn should_be_trap(l: u8, c: u8, r: u8) -> bool {
    const T: u8 = b'^';
    (l == T && c == T && r != T)
        || (l != T && c == T && r == T)
        || (l == T && c != T && r != T)
        || (l != T && c != T && r == T)
}

fn main() {
    let input = b"^.^^^..^^...^.^..^^^^^.....^...^^^..^^^^.^^.^^^^^^^^.^^.^^^^...^^...^^^^.^.^..^^..^..^.^^.^.^.......";
    let p1 = rows(input, 40);
    let p1: usize = p1
        .into_iter()
        .map(|r| r.into_iter().filter(|c| *c == b'.').count())
        .sum();
    println!("{p1}");

    let p2 = rows(input, 400000);
    let p2: usize = p2
        .into_iter()
        .map(|r| r.into_iter().filter(|c| *c == b'.').count())
        .sum();
    println!("{p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_row() {
        assert_eq!(b".^^^^", next_row(b"..^^.").as_slice());
        assert_eq!(b"^^..^", next_row(b".^^^^").as_slice());
    }
}
