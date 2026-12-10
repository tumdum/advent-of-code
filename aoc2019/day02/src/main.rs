use std::io::BufRead;

fn run(mut prog: Vec<usize>) -> Vec<usize> {
    let mut pc = 0;
    loop {
        let op = prog[pc];
        match op {
            99 => break,
            1 => {
                let dest = prog[pc+3];
                prog[dest] = prog[prog[pc+1]] + prog[prog[pc+2]];
            },
            2 => {
                let dest = prog[pc+3];
                prog[dest] = prog[prog[pc+1]] * prog[prog[pc+2]];
            },
            _ => {
                unimplemented!();
            }
        }
        pc += 4;
    }
    prog
}

#[test]
fn run_test() {
    assert_eq!(vec![2,0,0,0,99], run(vec![1,0,0,0,99]));
    assert_eq!(vec![2,3,0,6,99], run(vec![2,3,0,3,99]));
    assert_eq!(vec![2,4,4,5,99,9801], run(vec![2,4,4,5,99,0]));
    assert_eq!(vec![30,1,1,4,2,5,6,0,99], run(vec![1,1,1,4,99,5,6,0,99]));
}

fn main() {
    let mut prog : Vec<_> = std::io::BufReader::new(std::io::stdin())
        .split(',' as u8)
        .map(|l| String::from_utf8(l.unwrap()).unwrap().trim().to_owned().parse().unwrap())
        .collect();
    prog[1] = 12;
    prog[2] = 2;
    let after = run(prog.clone());
    println!("{}", after[0]);
    for noun in 0..=99 {
        for verb in 0..=99 {
            prog[1] = noun;
            prog[2] = verb;
            let after = run(prog.clone());
            let output = after[0];
            if output == 19690720 {
                println!("{}", 100 * noun + verb);
                return;
            }
        }
    }
}
