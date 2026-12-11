use anyhow::Result;
use std::time::{Duration, Instant};

use crate::input::token_groups;

fn parse(s: &[String]) -> Vec<usize> {
    let mut ret = vec![];
    for i in 0..s[0].len() {
        let c = s
            .iter()
            .map(|l| l.chars().nth(i).unwrap())
            .filter(|c| *c == '#')
            .count()
            - 1;
        ret.push(c);
    }
    ret
}

pub fn solve(input: &str, verify_expected: bool, output: bool) -> Result<Duration> {
    let s = Instant::now();
    let schematics: Vec<Vec<String>> = token_groups(input, "\n\n", None);

    let locks: Vec<&Vec<String>> = schematics
        .iter()
        .filter(|s| s[0].chars().all(|c| c == '#'))
        .collect();
    let keys: Vec<&Vec<String>> = schematics
        .iter()
        .filter(|s| s[0].chars().all(|c| c == '.'))
        .collect();

    let locks: Vec<Vec<usize>> = locks.into_iter().map(|l| parse(&l)).collect();
    let keys: Vec<Vec<usize>> = keys.into_iter().map(|l| parse(&l)).collect();

    let mut part1 = 0;
    for k in &keys {
        for l in &locks {
            assert_eq!(k.len(), l.len());

            let nok = k.iter().zip(l.iter()).map(|(k, l)| k + l).any(|s| s > 5);
            if !nok {
                part1 += 1;
            }
        }
    }

    let e = s.elapsed();
    if verify_expected {
        assert_eq!(3287, part1);
    }
    if output {
        println!("\t{}", part1);
    }

    Ok(e)
}
