fn monotonic_inc(v: &[u32]) -> bool {
    v.windows(2).find(|c| c[0] > c[1]).is_none()
}

fn correct(i: &i64) -> bool {
    let tmp : Vec<_> = format!("{}", i).chars().map(|c| c.to_digit(10).unwrap()).collect();
    tmp.windows(2).find(|c| c[0] == c[1]).is_some() && monotonic_inc(&tmp)
}

fn correct2(i: &i64) -> bool {
    let tmp : Vec<_> = format!("_{}_", i).chars().map(|c| c.to_digit(10).unwrap_or(10)).collect();
    tmp.windows(4).find(|c| c[0] != c[1] && c[1] == c[2] && c[2] != c[3]).is_some() &&
        monotonic_inc(&tmp[1..])
}

fn main() {
    assert!(correct(&122345));
    assert!(correct(&111111));
    assert!(correct(&111123));
    assert!(!correct(&135679));
    assert!(!correct(&123789));
    assert!(!correct(&223450));
    assert!(correct2(&112233));
    assert!(!correct2(&123444));
    assert!(correct2(&111122));

    println!("{}", (234208..=765869).filter(correct).count());
    println!("{}", (234208..=765869).filter(correct2).count());
}
