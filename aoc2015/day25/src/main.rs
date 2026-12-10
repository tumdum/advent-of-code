#[derive(Debug, Default)]
struct Cantor {
    x: i32,
    y: i32,
}

impl Iterator for Cantor {
    type Item = (i32, i32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.x == 0 && self.y == 0 {
            self.x = 1;
            self.y = 1;
        } else if self.y > 1 {
            self.x = self.x + 1;
            self.y = self.y - 1;
        } else {
            self.y = self.x + 1;
            self.x = 1;
        }

        Some((self.x, self.y))
    }
}

fn main() {
    let c = Cantor::default();
    let l = c.enumerate().find(|(_, p)| *p == (3029, 2947)).unwrap().0;

    let mut current = 20151125i64;
    for _ in 0..l {
        current = (current * 252533) % 33554393;
    }
    println!("{current}");
}
