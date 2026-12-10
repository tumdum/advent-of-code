const BASE: [i32; 4] = [0, 1, 0, -1];

fn pattern(input: &[i32], n: usize) -> impl Iterator<Item=i32> {
    let mut ret = vec![];
    for i in input {
        ret.extend(std::iter::repeat(i).take(n));
    }
    ret.into_iter().cycle().skip(1)
}

fn calc_nth<'a, I: Iterator<Item=&'a i32>>(input: I, n: usize) -> i32 {
    pattern(&BASE, n)
        .zip(input)
        .map(|p| p.0*p.1)
        .sum::<i32>()
        .abs() % 10
}

fn next<N: AsRef<[i32]>>(input: &N) -> Option<Vec<i32>> {
    Some((1..=input.as_ref().len()).map(|v| calc_nth(input.as_ref().iter(), v)).collect())
}

fn phase(input: &[i32], p: usize) -> Vec<i32> {
    std::iter::successors(Some(input.to_vec()), next).nth(p).unwrap()
}

fn to_string(v: &[i32]) -> String {
    v.iter().map(|i| ('0' as i32 + i) as u8 as char).collect()
}

fn next_simple<N: AsRef<[i32]>>(s: &N) -> Option<Vec<i32>> {
    let mut tmp = std::collections::VecDeque::new();
    let mut sum = 0;
    for i in s.as_ref().iter().rev() {
        sum = (sum + i) % 10;
        tmp.push_front(sum);
    }
    Some(tmp.into_iter().clone().collect())
}

// second half of numbers is just a sum of all numbers from give position 'i' till
// end in previous because base expanded is i-1 of 0 followed by len-i of 1.
fn part_b<I: Clone+Iterator<Item=i32>>(s: I) -> i64 {
    let offset : usize = to_string(&s.clone().take(7).collect::<Vec<_>>()).parse().unwrap();
    let start = Some(s.skip(offset).collect());
    to_string(&std::iter::successors(start, next_simple).nth(100).unwrap()[..8]).parse().unwrap()
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let input = input.trim();
    let nums : Vec<_> = input.chars().map(|c| c.to_digit(10).unwrap() as i32).collect();

    let part_a = phase(&nums, 100);
    println!("{}", to_string(&part_a[..8]));

    assert_eq!(84462026, part_b((0..10000).flat_map(|_| vec![0i32,3,0,3,6,7,3,2,5,7,7,2,1,2,9,4,4,0,6,3,4,9,1,5,6,5,4,7,4,6,6,4])));
    assert_eq!(78725270, part_b((0..10000).flat_map(|_| vec![0i32,2,9,3,5,1,0,9,6,9,9,9,4,0,8,0,7,4,0,7,5,8,5,4,4,7,0,3,4,3,2,3])));
    assert_eq!(53553731, part_b((0..10000).flat_map(|_| vec![0i32,3,0,8,1,7,7,0,8,8,4,9,2,1,9,5,9,7,3,1,1,6,5,4,4,6,8,5,0,5,1,7])));

    println!("{}", part_b((0..10000).flat_map(|_| nums.clone())));
}

#[test]
fn next_simple_test() {
    assert_eq!(next_simple(&[1,2,3,4,5]).unwrap(), vec![5, 4, 2, 9, 5]);
}
