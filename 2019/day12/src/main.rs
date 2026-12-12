#[macro_use]
extern crate lazy_static;
use regex::Regex;
use std::cell::RefCell;
use num::Integer;

lazy_static! {
    static ref RE : Regex = Regex::new(r"<x=(.+), y=(.+), z=(.+)>").unwrap();
}

#[derive(PartialOrd, Ord, Debug, PartialEq, Eq, Hash, Clone)]
struct Vec3 { x: i32, y: i32, z: i32 }

fn delta(a: i32, b: i32) -> i32 {
    match a.cmp(&b) {
        std::cmp::Ordering::Less    => {  1 }
        std::cmp::Ordering::Equal   => {  0 }
        std::cmp::Ordering::Greater => { -1 }
    }
}

impl Vec3 {
    fn v_delta(&self, o: &Vec3) -> Vec3 {
        Vec3{
            x: delta(self.x, o.x),
            y: delta(self.y, o.y),
            z: delta(self.z, o.z),
        }
    }
}

fn parse_vec(s: &str) -> Option<Vec3> {
    match RE.captures(s) {
        Some(c) => Some(Vec3{
            x: c[1].parse().unwrap(),
            y: c[2].parse().unwrap(),
            z: c[3].parse().unwrap(),
        }),
        None => None,
    }
}

impl std::ops::AddAssign<&Self> for Vec3 {
    fn add_assign(&mut self, other: &Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
}

impl std::ops::SubAssign<&Self> for Vec3 {
    fn sub_assign(&mut self, other: &Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
    }
}

impl std::ops::Add<&Vec3> for &Vec3 {
    type Output = Vec3;

    fn add(self, o: &Vec3) -> Vec3 {
        Vec3{ x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
}

fn parse(s: &str) -> Vec<Moon> {
    s.split("\n").flat_map(parse_vec).map(Moon::new).collect()
}

#[derive(PartialOrd, Ord, Debug, PartialEq, Eq, Hash, Clone)]
struct Moon { pos: Vec3, vel: Vec3 }

impl Moon {
    fn new(pos: Vec3) -> Self {
        Moon{ pos: pos, vel: Vec3{x: 0, y: 0, z: 0} }
    }

    fn move_step(self) -> Self {
        Moon{ pos: &self.pos + &self.vel, vel: self.vel.clone() }
    }

    fn total_energy(&self) -> i32 {
        (self.pos.x.abs() + self.pos.y.abs() + self.pos.z.abs()) *
            (self.vel.x.abs() + self.vel.y.abs() + self.vel.z.abs())
    }
}

fn apply_gravity<I: Iterator<Item=Moon>>(moons: I) -> impl Iterator<Item=Moon> {
    let mut tmp : Vec<_> = moons
        .map(|m| (m.pos, RefCell::new(m.vel)))
        .collect();
    for i in 0..tmp.len() {
        for j in (i+1)..tmp.len() {
            let d = tmp[i].0.v_delta(&tmp[j].0);
            *tmp[i].1.borrow_mut() += &d;
            *tmp[j].1.borrow_mut() -= &d;
        }
    }
    tmp.into_iter().map(|p| Moon{pos: p.0, vel: p.1.into_inner()})
}

fn step<A: AsRef<[Moon]>>(moons: &A) -> Option<Vec<Moon>> {
    Some(apply_gravity(moons.as_ref().iter().cloned()).map(Moon::move_step).collect())
}

fn step_n<A: AsRef<[Moon]>>(moons: A, n: usize) -> Vec<Moon> {
    std::iter::successors(Some(moons.as_ref().to_vec()), step).nth(n).unwrap()
}

fn find_cycles(s: &[Moon]) -> (i64, i64, i64) {
    let mut c = s.to_vec();
    let (mut xc, mut yc, mut zc) = (None, None, None);
    let matches_on = |c: &[Moon], g: &dyn Fn(&Vec3)->i32| g(&c[0].pos) == g(&s[0].pos) && [g(&c[0].vel), g(&c[1].vel), g(&c[2].vel)] == [0;3];
    for n in 1.. {
        c = step(&c).unwrap();
        if matches_on(&c, &|v| v.x) { xc.get_or_insert_with(|| n); }
        if matches_on(&c, &|v| v.y) { yc.get_or_insert_with(|| n); }
        if matches_on(&c, &|v| v.z) { zc.get_or_insert_with(|| n); }
        if let (Some(a), Some(b), Some(c)) = (xc, yc, zc) { return (a, b, c) }
    }
    unreachable!()
}

fn main() {
    use std::io::Read;

    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let moons = parse(&input);
    let after = step_n(&moons, 1000);
    dbg!(after.iter().map(Moon::total_energy).sum::<i32>());
    let (a, b, c) = dbg!(find_cycles(&moons));
    println!("{}", a.lcm(&b).lcm(&c));

}

#[test]
fn parse_vec_test() {
    assert_eq!(Some(Vec3{x: 1, y: -3, z: 134}),
        parse_vec("<x=1, y=-3, z=134>"));
}

#[test]
fn parse_test() {
    let moons = parse(include_str!("../input_test"));
    assert_eq!(4, moons.len());
    let after = step_n(&moons, 10);
    assert_eq!(179, after.iter().map(Moon::total_energy).sum());

    let moons = parse(include_str!("../input_test2"));
    let after = step_n(&moons, 100);
    assert_eq!(1940, after.iter().map(Moon::total_energy).sum());
}

#[test]
fn find_cycle_test() {
    let moons = parse(include_str!("../input_test2"));
    let (a, b, c) = find_cycles(&moons);
    assert_eq!(4686774924, a.lcm(&b).lcm(&c));
}

