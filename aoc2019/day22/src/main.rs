#[macro_use]
extern crate lazy_static;
extern crate num_bigint;
extern crate num_traits;

use num_bigint::ToBigInt;
use std::io::BufRead;
use regex::Regex;

lazy_static! {
    static ref NEW_RE : Regex =
        Regex::new(r"deal into new stack").unwrap();
    static ref CUT_RE : Regex =
        Regex::new(r"cut (.+)").unwrap();
    static ref INC_RE : Regex =
        Regex::new(r"deal with increment (.+)").unwrap();
}

#[derive(Debug)]
enum Technique {
    New,
    Cut(i64),
    Increment(usize),
}

impl Technique {
    fn to_f(&self, size: i128) -> F {
        match self {
            Technique::New => F{a: (-1).to_bigint().unwrap(), b: (size-1).to_bigint().unwrap()},
            Technique::Cut(n) => F{a: 1.to_bigint().unwrap(), b: (size-(*n as i128)).to_bigint().unwrap()},
            Technique::Increment(n) => F{a: n.to_bigint().unwrap(), b: 0.to_bigint().unwrap()},
        }
    }
}

fn parse(s: &str) -> Technique {
    if let Some(_) = NEW_RE.captures(s) {
        return Technique::New;
    }
    if let Some(c) = CUT_RE.captures(s) {
        return Technique::Cut(c[1].parse().unwrap());
    }
    if let Some(c) = INC_RE.captures(s) {
        return Technique::Increment(c[1].parse().unwrap());
    }
    unimplemented!()
}

#[derive(PartialEq, Debug, Clone)]
struct F {
    a: num_bigint::BigInt,
    b: num_bigint::BigInt,
}

impl F {
    fn eval(&self, v: &num_bigint::BigInt) -> num_bigint::BigInt {
        let r = &self.a * v + &self.b;
        assert_eq!(v, &self.invert(&r));
        r
    }

    fn eval_rem(&self, v: &num_bigint::BigInt, m: i128) -> num_bigint::BigInt {
        rem(&self.eval(v), &m.to_bigint().unwrap())
    }

    fn invert(&self, v: &num_bigint::BigInt) -> num_bigint::BigInt {
        (v - &self.b) / &self.a
    }

    fn combine(&self, inner: &Self) -> Self {
        let a = &self.a * &inner.a;
        let b = &self.a * &inner.b + &self.b;
        F{a, b}
    }

    fn invers(&self, size: &num_bigint::BigInt) -> (Box<dyn Fn(&num_bigint::BigInt)->num_bigint::BigInt>, num_bigint::BigInt) {
        let a = mod_inverse(&self.a, size);
        let aa = a.clone();
        let b = self.b.clone();
        let m = size.clone();
        let f = move |v: &num_bigint::BigInt| rem(&((v - &b) * &a), &m);
        (Box::new(f), aa)
    }

    fn simplify(&self, m: &num_bigint::BigInt) -> F {
        let a = &self.a % m;
        let b = &self.b % m;
        let s = F{a, b};
        let input = 3456.to_bigint().unwrap();
        assert_eq!(rem(&s.eval(&input), &m), rem(&self.eval(&input), &m));
        s
    }
}

fn combine(t: &[Technique], size: i128) -> F {
    let mut base = t[0].to_f(size);
    for i in 1..t.len() {
        base = t[i].to_f(size).combine(&base);
    }
    base
}

fn gcd_ext(a: &num_bigint::BigInt, b: &num_bigint::BigInt) -> (num_bigint::BigInt, num_bigint::BigInt) {
    if a == &0.to_bigint().unwrap() { 
        return (0.to_bigint().unwrap(), 1.to_bigint().unwrap())
    } 
  
    let (x1, y1) = gcd_ext(&(b%a), a);
  
    (y1 - (b/a) * &x1, x1)
}

fn mod_inverse(a: &num_bigint::BigInt, m: &num_bigint::BigInt) -> num_bigint::BigInt {
    let (x, _) = gcd_ext(a, m); 
    (x%m + m) % m
}

fn rem(a: &num_bigint::BigInt, m: &num_bigint::BigInt) -> num_bigint::BigInt {
    use crate::num_traits::Zero;

    let z = num_bigint::BigInt::zero();
    let r = a % m;
    if r < z {
        if m < &z {
            r - m
        } else {
            r + m
        }
    } else {
        r
    }
}

fn power(f: &F, bit: usize, m: &num_bigint::BigInt) -> F {
    let mut current : F = f.clone();
    for _ in 0..bit {
        current = current.combine(&current).simplify(m);
    }
    current
}

fn powers(n: i64) -> Vec<usize> {
    format!("{:b}", n)
        .chars()
        .map(|c| if c == '1' { true } else { false })
        .rev()
        .enumerate()
        .flat_map(|(i, b)| if b { Some(i) } else { None })
        .collect()
}

fn rise(f: &F, pow: i64, m: &num_bigint::BigInt) -> F {
    let pows = powers(pow);
    let ffs : Vec<_> = pows.iter().map(|p| power(f, *p, m)).collect();
    let mut f = ffs[0].clone();
    for n in 1..ffs.len() {
        f = f.combine(&ffs[n]).simplify(&m);
    }
    f
}

fn main() {
    let techniques : Vec<Technique> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|s| parse(&s.unwrap()))
        .collect();
    println!("{}", combine(&techniques, 10007).eval_rem(&2019.to_bigint().unwrap(), 10007));

    let f = combine(&techniques, 119315717514047i128);
    let part_b = rise(&f, 101741582076661i64, &119315717514047i128.to_bigint().unwrap());
    let (part_b_inv,_) = part_b.invers(&119315717514047i64.to_bigint().unwrap());
    println!("{}", part_b_inv(&2020.to_bigint().unwrap()));
}

#[cfg(test)]
fn apply(cards: &[i64],t: &Technique) -> Vec<i64> {
    match t {
        Technique::New =>
            cards.iter().rev().cloned().collect(),
        Technique::Cut(n) =>
            cards.iter().cycle().skip((cards.len() as i64 + *n) as usize).take(cards.len()).cloned().collect(),
        Technique::Increment(n) => {
            let mut ret = vec![0;cards.len()];
            let mut idx = 0;
            for c in cards {
                ret[idx] = *c;
                idx = (idx + *n as usize) % ret.len();
            }
            ret
        }
    }
}

#[cfg(test)]
fn apply_all(start: &[i64], techniques: &[Technique],v : i64) -> Vec<i64> {
    let mut c = start.to_vec();
    // println!("Index of {}: {}", v, index_of(&c, v));
    for t in techniques {
        let before = index_of(&c, v);
        c = apply(&c, &t);
        let i = index_of(&c, v);
        // println!("Index of {} after {:?}: {} -> {}", v, t, before, i);
        match t {
            Technique::New => {
                assert_eq!(i, start.len()-before-1);
            }
            Technique::Cut(n) => {
                let skip = (start.len() as i64 + *n) as usize %start.len();
                assert_eq!(i, ((start.len()+before)-skip)%start.len());
            }
            Technique::Increment(n) => {
                assert_eq!(i, (before*n)%start.len())
            }
        }
    }
    c
}

#[test]
fn apply_test() {
    let start = &[0,1,2,3,4,5,6,7,8,9];
    assert_eq!(vec![9,8,7,6,5,4,3,2,1,0], apply(start, &Technique::New));
    assert_eq!(vec![3,4,5,6,7,8,9,0,1,2], apply(start, &Technique::Cut(3)));
    assert_eq!(vec![6,7,8,9,0,1,2,3,4,5], apply(start, &Technique::Cut(-4)));
    assert_eq!(vec![0,7,4,1,8,5,2,9,6,3], apply(start, &Technique::Increment(3)));
}

#[test]
fn foo() {
    use num_traits::sign::Signed;

    let start = &[0,1,2,3,4,5,6,7,8,9];
    let t = &[Technique::Increment(57), Technique::New, Technique::Cut(-3)];
    let f1 = t[0].to_f(start.len() as i128);
    let f2 = t[1].to_f(start.len() as i128);
    let f3 = t[2].to_f(start.len() as i128);
    let v = 8;
    apply_all(start, t, v);
    println!("OOOOOOOOOOOOO");
    let f = dbg!(f3.combine(&f2.combine(&f1)));
    assert_eq!(6.to_bigint().unwrap(),
        dbg!(start.len().to_bigint().unwrap() - f.eval(&v.to_bigint().unwrap()).abs() % start.len() as i128));
        // dbg!(start.len() as i128 - f.eval(v as i128).abs() % start.len() as i128));
}

#[cfg(test)]
fn index_of(n: &[i64], v: i64) -> usize {
    n.iter().enumerate().find(|(_, val)| **val == v).unwrap().0
}

#[test]
fn power_test() {
    let m = 100000.to_bigint().unwrap();
    let f = F{a: 123.to_bigint().unwrap(), b: 321.to_bigint().unwrap() };
    assert_eq!(f, power(&f, 0, &m));
    let f2 = f.combine(&f);
    assert_eq!(f2, power(&f, 1, &m));
    let f4 = f2.combine(&f2).simplify(&m);
    assert_eq!(f4, power(&f, 2, &m));
    let f8 = f4.combine(&f4).simplify(&m);
    assert_eq!(f8, power(&f, 3, &m));
    let f16 = f8.combine(&f8).simplify(&m);
    assert_eq!(f16, power(&f, 4, &m));

    let f_32 = f16.combine(&f16).simplify(&m);
    assert_eq!(f_32, power(&f, 5, &m));

    let f_64 = f_32.combine(&f_32).simplify(&m);
    assert_eq!(f_64, power(&f, 6, &m));
}

#[cfg(test)]
fn t_apply(techniques: &[Technique], input: &[i64], n: usize) -> Vec<i64> {
    let mut current = input.to_vec();
    for _ in 0..n {
        current = apply_all(&current, techniques, 0);
    }
    current
}

#[test]
fn bar() {
    let input : Vec<i64> = (0..10007).collect();
    let m = input.len().to_bigint().unwrap();
    let techniques : Vec<Technique> = include_str!("../input")
        .split("\n")
        .filter(|s| s.len() > 0)
        .map(|s| parse(&s))
        .collect();
    let f = combine(&techniques, input.len() as i128);
    {
        let one = t_apply(&techniques, &input, 1);
        assert_eq!(2019, one[3377]);
        assert_eq!(3377.to_bigint().unwrap(),
            f.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128));
        let (inv,_) = f.invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), 
            rem(&inv(&3377.to_bigint().unwrap()), &m));
        assert_eq!(rise(&f, 1, &m), f);

        let two = t_apply(&techniques, &input, 2);
        let pos_2019 = index_of(&two, 2019);
        assert_eq!(2019, two[pos_2019]);
        let f2 = f.combine(&f);
        assert_eq!(pos_2019.to_bigint().unwrap(),
            f2.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128));
        let (inv,_) = f2.invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), 
            rem(&inv(&pos_2019.to_bigint().unwrap()), &m));
        let (inv,_) = f2.simplify(&m).invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), 
            rem(&inv(&pos_2019.to_bigint().unwrap()), &m));
        assert_eq!(rise(&f, 2, &m), f2.simplify(&m));
    }

    {
        let applied = t_apply(&techniques, &input, 4);
        let pos_2019 = index_of(&applied, 2019);
        assert_eq!(2019, applied[pos_2019]);

        let combined = f.combine(&f).combine(&f).combine(&f);
        assert_eq!(pos_2019.to_bigint().unwrap(),
            combined.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128));
        let (inv,_) = combined.invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), inv(&pos_2019.to_bigint().unwrap()));
        let (inv,_) = combined.simplify(&m).invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), inv(&pos_2019.to_bigint().unwrap()));

        let combined_p = rise(&f, 4, &m);
        assert_eq!(combined_p, combined.simplify(&m));
        assert_eq!(pos_2019.to_bigint().unwrap(),
            combined_p.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128));
        let (inv,_) = combined_p.simplify(&m).invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), inv(&pos_2019.to_bigint().unwrap()));
    }

    {
        let applied = t_apply(&techniques, &input, 5);
        let pos_2019 = dbg!(index_of(&applied, 2019));
        assert_eq!(2019, applied[pos_2019]);
        let pos_2019 = pos_2019.to_bigint().unwrap();

        let one = f.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128);
        println!("one: {}", one);
        let two = f.eval_rem(&one, input.len() as i128);
        println!("two: {}", two);
        let three  = f.eval_rem(&two, input.len() as i128);
        println!("three: {}", three);
        let four  = f.eval_rem(&three, input.len() as i128);
        println!("four: {}", four);
        let five  = f.eval_rem(&four, input.len() as i128);
        println!("five: {}", five);

        let (inv,_) = f.invers(&m);
        let four_i = inv(&five);
        println!("four_i: {}", four_i);
        let three_i = inv(&four_i);
        println!("three_i: {}", three_i);
        let two_i = inv(&three_i);
        println!("two_i: {}", two_i);
        let one_i = inv(&two_i);
        println!("one_i: {}", one_i);
        let zero_i = inv(&one_i);
        println!("zero_i: {}", zero_i);

        let f5 = rise(&f, 5, &m);
        dbg!(f5.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128).to_str_radix(10));
        let (f5i, _) = f5.invers(&m);
        dbg!(f5i(&pos_2019).to_str_radix(10));

        let f4 = rise(&f, 4, &m);
        dbg!(f4.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128).to_str_radix(10));
        let (f4i, _) = f4.invers(&m);
        dbg!(f4i(&pos_2019).to_str_radix(10));
        dbg!(index_of(&applied, 7988));

    }

    {
        let ten = t_apply(&techniques, &input, 10);
        let pos_2019 = index_of(&ten, 2019);
        assert_eq!(2019, ten[pos_2019]);

        let f10 = f
            .combine(&f).combine(&f).combine(&f)
            .combine(&f).combine(&f).combine(&f)
            .combine(&f).combine(&f).combine(&f);
        assert_eq!(pos_2019.to_bigint().unwrap(),
            f10.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128));
        let (inv,_) = f10.invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), inv(&pos_2019.to_bigint().unwrap()));
        let (inv,_) = f10.simplify(&m).invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), inv(&pos_2019.to_bigint().unwrap()));

        let f10p = rise(&f, 10, &m);
        assert_eq!(f10p, f10.simplify(&m));
        assert_eq!(pos_2019.to_bigint().unwrap(),
            f10p.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128));
        let (inv,_) = f10p.simplify(&m).invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), inv(&pos_2019.to_bigint().unwrap()));
    }

    {
        let f12 = f
            .combine(&f).combine(&f).combine(&f)
            .combine(&f).combine(&f).combine(&f)
            .combine(&f).combine(&f).combine(&f)
            .combine(&f).combine(&f);
        let twelve = t_apply(&techniques, &input, 12);
        let pos_2019 = index_of(&twelve, 2019);
        assert_eq!(2019, twelve[pos_2019]);
        let f12 = f12.simplify(&m);
        let f12p = rise(&f, 12, &m);
        assert_eq!(f12p, f12);
        assert_eq!(pos_2019.to_bigint().unwrap(), f12p.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128));
        let (inv,_) = f12.invers(&m);
        assert_eq!(2019.to_bigint().unwrap(), inv(&pos_2019.to_bigint().unwrap()));
    }

    {
        let f11 = f
            .combine(&f).combine(&f).combine(&f)
            .combine(&f).combine(&f).combine(&f)
            .combine(&f).combine(&f).combine(&f)
            .combine(&f);
        let eleven = t_apply(&techniques, &input, 11);
        let pos_2019 = index_of(&eleven, 2019);
        assert_eq!(2019, eleven[pos_2019]);
        let f11 = f11.simplify(&m);
        let f11p = rise(&f, 11, &m);
        assert_eq!(f11p, f11);
        assert_eq!(pos_2019.to_bigint().unwrap(),
            f11p.eval_rem(&2019.to_bigint().unwrap(), input.len() as i128));
    }
}

