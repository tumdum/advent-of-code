use std::io::Read;

fn solve_a(input: &str) -> i32 {
   input.chars().filter(|c| *c == '(').count() as i32  -
       input.chars().filter(|c| *c == ')').count() as i32
}

fn solve_b(input: &str) -> usize {
    let mut level = 0;
    for (i, c) in input.chars().enumerate() {
        if c == '(' {
            level += 1;
        } else {
            level -= 1;
        }
        if level < 0 {
            return i+1
        }
    }
    unreachable!();
}

fn main() {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf).unwrap();
    println!("{}", solve_a(buf.trim()));
    println!("{}", solve_b(buf.trim()));
}

#[test]
fn solve_a_test() {
    assert_eq!(0, solve_a("(())"));
    assert_eq!(0, solve_a("()()"));
    assert_eq!(3, solve_a("((("));
    assert_eq!(3, solve_a("(()(()("));
    assert_eq!(3, solve_a("))((((("));
    assert_eq!(-1, solve_a("())"));
    assert_eq!(-1, solve_a("))("));
    assert_eq!(-3, solve_a(")))"));
    assert_eq!(-3, solve_a(")())())"));
}

#[test]
fn solve_b_test() {
    assert_eq!(1, solve_b(")"));
    assert_eq!(5, solve_b("()())"));
}
