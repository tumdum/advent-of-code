use std::{fmt::Display, io::stdin};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Cond {
    Gt(i64),
    Lt(i64),
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Op {
    Add(i64, Option<Cond>),
    Sub(i64, Option<Cond>),
}

impl Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Op::Add(add, None) => write!(f, "acc = acc + {add}"),
            Op::Add(add, Some(Cond::Gt(c))) => write!(f, "acc = acc + {add} if acc > {c}"),
            Op::Add(add, Some(Cond::Lt(c))) => write!(f, "acc = acc + {add} if acc < {c}"),
            Op::Sub(sub, None) => write!(f, "acc = {sub} - acc"),
            Op::Sub(sub, Some(Cond::Gt(c))) => write!(f, "acc = {sub} - acc if acc > {c}"),
            Op::Sub(sub, Some(Cond::Lt(c))) => write!(f, "acc = {sub} - acc if acc < {c}"),
        }
    }
}

impl Op {
    fn exec(&self, acc: i64) -> i64 {
        match self {
            Op::Add(add, None) => acc + add,
            Op::Add(add, Some(Cond::Gt(c))) => {
                if acc > *c {
                    acc + add
                } else {
                    acc
                }
            }
            Op::Add(add, Some(Cond::Lt(c))) => {
                if acc < *c {
                    acc + add
                } else {
                    acc
                }
            }
            Op::Sub(sub, None) => sub - acc,
            Op::Sub(sub, Some(Cond::Gt(c))) => {
                if acc > *c {
                    sub - acc
                } else {
                    acc
                }
            }
            Op::Sub(sub, Some(Cond::Lt(c))) => {
                if acc < *c {
                    sub - acc
                } else {
                    acc
                }
            }
        }
    }
}

fn parse_cond(s: &[&str]) -> Cond {
    match s[7] {
        "<" => Cond::Lt(s[8].parse().unwrap()),
        ">" => Cond::Gt(s[8].parse().unwrap()),
        _ => todo!(),
    }
}

fn parse(s: &str) -> Op {
    let s: Vec<&str> = s.split_whitespace().collect();
    if s[3] == "-" {
        let v = s[2].parse().unwrap();
        if s.len() == 9 {
            return Op::Sub(v, Some(parse_cond(&s)));
        }
        debug_assert_eq!(5, s.len());
        return Op::Sub(v, None);
    } else if s[3] == "+" {
        let v = s[4].parse().unwrap();
        if s.len() == 9 {
            return Op::Add(v, Some(parse_cond(&s)));
        }
        debug_assert_eq!(5, s.len());
        return Op::Add(v, None);
    }
    todo!()
}

fn run(mut acc: i64, prog: &[Op]) -> i64 {
    for p in prog {
        acc = p.exec(acc);
    }
    acc
}

#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
struct Interval {
    f: i64, // first
    l: i64, // last
}

impl Interval {
    #[cfg(test)]
    fn contains(&self, v: i64) -> bool {
        v <= self.l && v >= self.f
    }

    fn is_empty(&self) -> bool {
        self.f > self.l
    }

    fn size(&self) -> i64 {
        self.l - self.f + 1
    }

    // self + add
    fn add(&self, add: i64) -> Self {
        Self {
            f: self.f + add,
            l: self.l + add,
        }
    }

    // sub - self
    fn sub(&self, sub: i64) -> Self {
        Self {
            f: sub - self.l,
            l: sub - self.f,
        }
    }

    fn merge(&self, other: &Self) -> Option<Self> {
        assert!(self.f <= other.f);
        if other.f <= (self.l + 1) {
            return Some(Self {
                f: self.f,
                l: self.l.max(other.l),
            });
        }
        None
    }

    fn process(&self, op: &Op) -> Vec<Interval> {
        match op {
            Op::Add(add, None) => {
                // acc      = add + acc
                // [f..=l]  = add + acc
                // [f..=l]  - add = acc
                // [f-add..=l-add] = acc
                vec![self.add(-add)]
            }
            Op::Add(add, Some(Cond::Gt(c))) => {
                // write!(f, "acc + {add} if acc > {c}"),
                // acc == acc + add if acc > c
                // self.val == acc + add if self.val > c
                //
                // acc >  c           => self.val == acc + add
                //                       self.val - add == acc
                // self.val - add > c => self.val - add == acc
                //
                // acc      <= c => self.val == acc
                // self.val <= c => self.val == acc
                let l = Self {
                    f: self.f,
                    l: *c.min(&self.l),
                };
                let r = Self {
                    f: (c + 1).max(self.f - add),
                    l: self.l - add,
                };
                let mut ret = vec![];
                if !l.is_empty() {
                    ret.push(l);
                }
                if !r.is_empty() {
                    ret.push(r);
                }
                ret
            }
            Op::Add(add, Some(Cond::Lt(c))) => {
                // acc = acc + add if acc < c
                // acc <  c => self.val == acc + add
                //             self.val - add == acc
                // self.val - add < c => self.val - add == acc
                // self.val < c + add => self.val - add == acc
                //
                // acc >= c => self.val == acc
                // self.val >= c => self.val == acc
                let l = Self {
                    f: self.f - add,
                    l: (c - 1).min(self.l - add),
                };
                let r = Self {
                    f: *c.max(&self.f),
                    l: self.l,
                };
                let mut ret = vec![];
                if !l.is_empty() {
                    ret.push(l);
                }
                if !r.is_empty() {
                    ret.push(r);
                }
                ret
            }
            Op::Sub(sub, None) => {
                // self = sub - acc
                // acc  = sub - self
                // acc  = sub - [f..=l]
                // acc  = [sub-l..=sub-f]
                vec![self.sub(*sub)]
            }
            Op::Sub(sub, Some(Cond::Gt(c))) => {
                // write!(f, "{sub} - acc if acc > {c}"),
                // acc = sub - acc if acc > c
                // acc > c         => val = sub - acc
                //                    acc = sub - val
                // (sub - val) > c => acc = sub - val
                //
                // acc <= c        => val = acc
                // val <= c           val = acc
                let l = Self {
                    f: (c + 1).max(sub - self.l),
                    l: sub - self.f,
                };
                let r = Self {
                    f: self.f,
                    l: *c.min(&self.l),
                };
                let mut ret = vec![];
                if !l.is_empty() {
                    ret.push(l);
                }
                if !r.is_empty() {
                    ret.push(r);
                }
                ret
            }
            Op::Sub(sub, Some(Cond::Lt(c))) => {
                // write!(f, "{sub} - acc if acc < {c}"),
                // acc = sub - acc if acc < c
                // acc < c       => val = sub - acc
                //                  acc = sub - val
                // sub - val < c => acc = sub - val
                //
                // acc >= c      => acc = val
                let l = Self {
                    f: sub - self.l,
                    l: (c - 1).min(sub - self.f),
                };
                let r = Self {
                    f: *c.max(&self.f),
                    l: self.l,
                };
                let mut ret = vec![];
                if !l.is_empty() {
                    ret.push(l);
                }
                if !r.is_empty() {
                    ret.push(r);
                }
                ret
            }
        }
    }
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let prog: Vec<Op> = lines.unwrap().into_iter().map(|s| parse(&s)).collect();

    println!("{}", run(2026, &prog));

    let mut intervals = vec![Interval { f: 2026, l: 2026 }];
    for p in prog.into_iter().rev() {
        let mut next_intervals: Vec<Interval> =
            intervals.iter().flat_map(|s| s.process(&p)).collect();
        next_intervals.sort_unstable();
        // suboptimal, but good enough
        intervals = next_intervals
            .chunks(2)
            .flat_map(|c| {
                if c.len() == 1 {
                    return c.to_vec();
                }
                if let Some(m) = c[0].merge(&c[1]) {
                    return vec![m];
                } else {
                    return c.to_vec();
                }
            })
            .collect();
    }
    let p2: i64 = intervals.into_iter().map(|s| s.size()).sum();
    println!("{p2}");
}

#[test]
fn test_parse() {
    assert_eq!(parse("acc = 1538 - acc"), Op::Sub(1538, None));
    assert_eq!(parse("acc = acc + 513"), Op::Add(513, None));
    assert_eq!(
        parse("acc = acc + 48 if acc < 460"),
        Op::Add(48, Some(Cond::Lt(460)))
    );
    assert_eq!(
        parse("acc = 2109 - acc if acc > 1055"),
        Op::Sub(2109, Some(Cond::Gt(1055)))
    );
}

#[test]
fn test_interval_process() {
    let op = Op::Add(-359, None);
    let start = Interval { f: 2026, l: 3000 };
    let result = start.process(&op);
    assert_eq!(
        vec![Interval {
            f: 2026 + 359,
            l: 3000 + 359,
        }],
        result
    );
    for v in result[0].f..=result[0].l {
        assert!(start.contains(run(v, &[op])));
    }

    let op = Op::Sub(-359, None);
    assert_eq!("acc = -359 - acc", format!("{op}"));
    // 2026 = -359 - acc
    // acc = -359 - 2026
    let start = Interval { f: 2026, l: 3000 };
    let result = start.process(&op);
    assert_eq!(
        vec![Interval {
            f: -359 - 3000,
            l: -359 - 2026,
        }],
        result
    );
    for v in result[0].f..=result[0].l {
        assert!(start.contains(run(v, &[op])));
    }

    // 9:   acc = acc + -1 if acc < 2384
    // 2026 = acc + -1 if acc < 2384
    // if acc < 2384   => 2026 = acc + -1 => 2026 - -1 = acc
    // if acc >= 2384  => 2026 = acc

    let op = Op::Add(-1, Some(Cond::Lt(2384)));
    assert_eq!("acc = acc + -1 if acc < 2384", format!("{op}"));

    let start = Interval { f: 2026, l: 3000 };
    let result = start.process(&op);
    let expected = vec![Interval { f: 2027, l: 2383 }, Interval { f: 2384, l: 3000 }];
    assert_eq!(expected, result);
    for r in result {
        assert!(!r.is_empty());
        for v in r.f..=r.l {
            assert!(start.contains(run(v, &[op])));
        }
    }

    // acc = acc + 1500 if acc < 1000
    // 2026 == acc + 1500 if acc < 1000
    // if acc < 1000 => 2026 == acc + 1500
    //                  2026 - 1500 == acc
    //                  526 == acc
    //          else => 2026 == acc
    let op = Op::Add(1500, Some(Cond::Lt(1000)));
    assert_eq!("acc = acc + 1500 if acc < 1000", format!("{op}"));
    let start = Interval { f: 2026, l: 2026 };
    let result = start.process(&op);
    let expected = vec![Interval { f: 526, l: 526 }, Interval { f: 2026, l: 2026 }];
    assert_eq!(expected, result);
    for r in result {
        assert!(!r.is_empty());
        for v in r.f..=r.l {
            assert!(start.contains(run(v, &[op])));
        }
    }

    let op = Op::Add(1500, Some(Cond::Lt(1000)));
    assert_eq!("acc = acc + 1500 if acc < 1000", format!("{op}"));
    let start = Interval { f: 2026, l: 2030 };
    let result = start.process(&op);
    let expected = vec![Interval { f: 526, l: 530 }, Interval { f: 2026, l: 2030 }];
    assert_eq!(expected, result);
    for r in result {
        assert!(!r.is_empty());
        for v in r.f..=r.l {
            assert!(start.contains(run(v, &[op])));
        }
    }

    // acc = acc + 1500 if acc > 1000
    // acc = nil
    let op = Op::Add(1500, Some(Cond::Gt(1000)));
    let start = Interval { f: 2026, l: 2026 };
    let result = start.process(&op);
    let expected: Vec<Interval> = vec![];
    assert_eq!(expected, result);

    // acc = acc + -1500 if acc > 3000
    // acc > 3000  => 2026 = acc + -1500
    //                2026 - -1500 = acc
    //                3526 = acc
    // acc <= 3000 => 2026 = acc
    let op = Op::Add(-1500, Some(Cond::Gt(3000)));
    let start = Interval { f: 2026, l: 2026 };
    let result = start.process(&op);
    let expected = vec![Interval { f: 2026, l: 2026 }, Interval { f: 3526, l: 3526 }];
    assert_eq!(expected, result);
    for r in result {
        assert!(!r.is_empty());
        for v in r.f..=r.l {
            assert!(start.contains(run(v, &[op])));
        }
    }

    // acc = 6000 - acc if acc > 2027
    // acc > 2027  => 2026 = 6000 - acc
    //                acc  = 6000 - 2026
    //                acc  = 3974
    // acc <= 2027 => 2026 = acc

    let op = Op::Sub(6000, Some(Cond::Gt(2027)));
    assert_eq!("acc = 6000 - acc if acc > 2027", format!("{op}"));
    let start = Interval { f: 2026, l: 2026 };
    let result = start.process(&op);
    let expected = vec![Interval { f: 3974, l: 3974 }, Interval { f: 2026, l: 2026 }];
    assert_eq!(expected, result);
    for r in result {
        assert!(!r.is_empty());
        for v in r.f..=r.l {
            assert!(start.contains(run(v, &[op])));
        }
    }

    // acc = 1000 - acc if acc < 2025
    // if acc < 2025  => 2026 = 1000 - acc
    //                   acc  = 1000 - 2026
    //                   acc  = -1026
    // if acc >= 2025 => 2026 = acc
    let op = Op::Sub(1000, Some(Cond::Lt(2025)));
    assert_eq!("acc = 1000 - acc if acc < 2025", format!("{op}"));
    let start = Interval { f: 2026, l: 2030 };
    let result = start.process(&op);
    let expected = vec![
        Interval { f: -1030, l: -1026 },
        Interval { f: 2026, l: 2030 },
    ];
    assert_eq!(expected, result);
    for r in result {
        assert!(!r.is_empty());
        for v in r.f..=r.l {
            assert!(start.contains(run(v, &[op])));
        }
    }
}
