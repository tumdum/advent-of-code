use std::{
    cmp::Reverse,
    collections::{BTreeSet, HashSet},
    io::stdin,
};

struct Selection {
    selected: i64,
    rest: Vec<i64>,
    target: i64,
}

fn select(cands: &[i64], target: i64) -> Vec<Selection> {
    let mut ret = vec![];
    for i in 0..cands.len() {
        if cands[i] <= target {
            let selected = cands[i];
            let mut rest = cands.to_vec();
            rest.remove(i);
            let new_target = target - selected;
            ret.push(Selection {
                selected,
                rest,
                target: new_target,
            });
        }
    }
    ret
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Partial {
    selected: BTreeSet<i64>,
    rest: Vec<i64>,
}
fn select_all(cands: &[i64], target: i64) -> HashSet<BTreeSet<i64>> {
    let mut max_l = cands.len();
    let mut ret: HashSet<Partial> = HashSet::default();
    ret.insert(Partial {
        selected: Default::default(),
        rest: cands.to_vec(),
    });
    while !ret.is_empty() {
        let mut changes = false;
        let mut new_ret: HashSet<Partial> = HashSet::default();
        for p in ret {
            let sum: i64 = p.selected.iter().copied().sum();
            if sum == target {
                max_l = max_l.min(p.selected.len());
                new_ret.insert(p);
            } else if sum < target {
                let options = select(&p.rest, target - sum);
                for s in options {
                    let mut selected = p.selected.clone();
                    selected.insert(s.selected);
                    if selected.len() > max_l {
                        continue;
                    }
                    let new_p = Partial {
                        selected,
                        rest: s.rest,
                    };
                    new_ret.insert(new_p);
                    changes = true;
                }
            } else {
                unreachable!()
            }
        }

        ret = new_ret;
        if !changes {
            break;
        }
    }
    let mut f = HashSet::new();
    for x in ret {
        assert_eq!(target, x.selected.iter().sum());
        f.insert(x.selected.into_iter().collect());
    }
    f
}

fn main() {
    let lines: Result<_, _> = stdin().lines().collect();
    let lines: Vec<String> = lines.unwrap();
    let presents: Vec<i64> = lines.into_iter().map(|l| l.parse().unwrap()).collect();
    let total: i64 = presents.iter().copied().sum();

    let selected = select_all(&presents, total / 3);
    let mut selected: Vec<(BTreeSet<i64>, i64)> = selected
        .into_iter()
        .map(|s| {
            let qe = s.iter().product();
            (s, qe)
        })
        .collect();
    selected.sort_unstable_by_key(|(s, qe)| Reverse((s.len(), *qe)));
    println!("{}", selected.last().unwrap().1);

    let selected = select_all(&presents, total / 4);
    let mut selected: Vec<(BTreeSet<i64>, i64)> = selected
        .into_iter()
        .map(|s| {
            let qe = s.iter().product();
            (s, qe)
        })
        .collect();
    selected.sort_unstable_by_key(|(s, qe)| Reverse((s.len(), *qe)));
    println!("{}", selected.last().unwrap().1);
}
