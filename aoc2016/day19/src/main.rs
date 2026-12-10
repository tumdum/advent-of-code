use std::collections::VecDeque;

fn round(elfs: &mut VecDeque<u64>, to: usize) -> usize {
    let from = (to + 1) % elfs.len();
    elfs.remove(from);
    from
}

fn round2(elfs: &mut VecDeque<u64>, to_idx: usize) -> usize {
    let from_idx = (to_idx + elfs.len() / 2) % elfs.len();
    elfs.remove(from_idx);
    from_idx
}

fn find(mut elfs: VecDeque<u64>, round: impl Fn(&mut VecDeque<u64>, usize) -> usize) -> u64 {
    let mut next = 0;
    while elfs.len() > 1 {
        if round(&mut elfs, next) < next {
            next -= 1;
        }
        next = (next + 1) % elfs.len();
    }
    elfs[0]
}

fn main() {
    let input = 3017957;
    let elfs: VecDeque<u64> = (1..=input).collect();
    println!("{}", find(elfs, round));
    let elfs: VecDeque<u64> = (1..=input).collect();
    println!("{}", find(elfs, round2));
}
