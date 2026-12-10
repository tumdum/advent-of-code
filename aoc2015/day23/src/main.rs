use std::{convert::Infallible, io::stdin, str::FromStr};

#[derive(Debug, Default)]
struct Machine {
    reg: [u64; 2],
}

impl Machine {
    fn run(&mut self, prog: &[Ins]) {
        let mut pc = 0i16;
        loop {
            let Some(i) = prog.get(pc as usize) else {
                break;
            };
            match i {
                Ins::Hlf(r) => {
                    self.reg[*r as usize] /= 2;
                }
                Ins::Tpl(r) => {
                    self.reg[*r as usize] *= 3;
                }
                Ins::Inc(r) => {
                    self.reg[*r as usize] += 1;
                }
                Ins::Jmp(offset) => {
                    pc += offset;
                    continue;
                }
                Ins::Jie(r, offset) => {
                    if self.reg[*r as usize] % 2 == 0 {
                        pc += offset;
                        continue;
                    }
                }
                Ins::Jio(r, offset) => {
                    if self.reg[*r as usize] == 1 {
                        pc += offset;
                        continue;
                    }
                }
            }
            pc += 1;
        }
    }
}

enum Ins {
    Hlf(u8),
    Tpl(u8),
    Inc(u8),
    Jmp(i16),
    Jie(u8, i16),
    Jio(u8, i16),
}

impl FromStr for Ins {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn reg(s: &str) -> u8 {
            if s == "a" {
                return 0;
            }
            if s == "b" {
                return 1;
            }
            unreachable!()
        }
        fn offset(s: &str) -> i16 {
            if let Some(s) = s.strip_prefix("+") {
                s.parse().unwrap()
            } else {
                s.parse().unwrap()
            }
        }
        let mut s = s.splitn(2, ' ');
        let ins = s.next().unwrap();
        let rest = s.next().unwrap();
        match ins {
            "inc" => return Ok(Ins::Inc(reg(rest))),
            "hlf" => return Ok(Ins::Hlf(reg(rest))),
            "tpl" => return Ok(Ins::Tpl(reg(rest))),
            "jmp" => {
                let offset = offset(rest);
                Ok(Ins::Jmp(offset))
            }
            "jio" => {
                let mut s = rest.split(", ");
                let reg = reg(s.next().unwrap());
                let offset = offset(s.next().unwrap());
                Ok(Ins::Jio(reg, offset))
            }
            "jie" => {
                let mut s = rest.split(", ");
                let reg = reg(s.next().unwrap());
                let offset = offset(s.next().unwrap());
                Ok(Ins::Jie(reg, offset))
            }
            _ => {
                todo!("{} '{}'", ins, rest);
            }
        }
    }
}

fn main() {
    let lines: Result<_, _> = stdin().lines().collect();
    let lines: Vec<String> = lines.unwrap();
    let ins: Vec<Ins> = lines.into_iter().map(|s| s.parse().unwrap()).collect();

    let mut m = Machine::default();
    m.run(&ins);
    println!("{}", m.reg[1]);

    let mut m = Machine::default();
    m.reg[0] = 1;
    m.run(&ins);
    println!("{}", m.reg[1]);
}
