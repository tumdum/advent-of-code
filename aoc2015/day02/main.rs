use std::io::{BufRead,BufReader};

#[derive(PartialEq, Debug)]
struct Present {
    w: i32,
    h: i32,
    l: i32
}

impl Present {

    fn new(w: i32, h: i32, l: i32) -> Present {
        Present{w, h, l}
    }

    fn area(&self) -> i32 {
        let a = 2 * self.l * self.w;
        let b = 2 * self.w * self.h;
        let c = 2 * self.h * self.l;
        let smallest = if a < b { a } else { b };
        let smallest = if smallest < c { smallest } else { c };
        a + b + c + smallest / 2
    }

    fn ribbon(&self) -> i32 {
        let bow = self.w * self.h * self.l;
        let a = (self.l + self.w) * 2;
        let b = (self.w + self.h) * 2;
        let c = (self.h + self.l) * 2;
        let smallest = if a < b { a } else { b };
        let smallest = if smallest < c { smallest } else { c };
        smallest + bow
    }
}

fn parse(input: &str) -> Present {
    let r : Vec<i32> = input.split('x').map(|s| s.parse().unwrap()).collect();
    Present::new(r[0], r[1], r[2])
}

fn main() {
    let r = BufReader::new(std::io::stdin());
    let presents : Vec<Present> = r.lines().map(|r| parse(&r.unwrap())).collect();

    let area : i32 = presents.iter().map(Present::area).sum();
    println!("{}", area);
    let ribbon : i32 =  presents.iter().map(Present::ribbon).sum();
    println!("{}", ribbon);
}

#[test]
fn area_test() {
    assert_eq!(58, Present::new(2,3,4).area());
    assert_eq!(43, Present::new(1,1,10).area());
}

#[test]
fn parse_test() {
    assert_eq!(Present::new(2,3,4), parse("2x3x4"));
    assert_eq!(Present::new(1,1,10), parse("1x1x10"));
}
