extern crate md5;

fn solve(prefix: &str, dificulty: &str) -> i32 {
    for i in 1.. {
        let candidate = format!("{}{}", prefix, i);
        let dig = md5::compute(candidate);
        if format!("{:x}", dig).starts_with(dificulty) {
            return i
        }
    }
    unreachable!();
}

fn main() {
    println!("{}", solve("bgvyzdsv", "00000"));
    println!("{}", solve("bgvyzdsv", "000000"));
}
