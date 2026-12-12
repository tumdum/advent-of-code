use rayon::prelude::*;
use rustc_hash::FxHashSet as HashSet;
use std::{collections::BTreeSet, io::stdin};

#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord, Hash)]
enum Item {
    Generator(String),
    Microchip(String),
}

fn parse() -> Vec<Vec<Item>> {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    lines
        .unwrap()
        .into_iter()
        .map(|line| {
            let (_, contents) = line
                .trim_end_matches('.')
                .split_once(" floor contains ")
                .unwrap();
            if contents == "nothing relevant" {
                return vec![];
            }
            contents
                .split(", ")
                .flat_map(|part| part.split(" and "))
                .map(|part| {
                    let (_, item) = part.trim_start_matches("and ").split_once(' ').unwrap();
                    if let Some(element) = item.strip_suffix("-compatible microchip") {
                        Item::Microchip(element.to_owned())
                    } else {
                        Item::Generator(item.strip_suffix(" generator").unwrap().to_owned())
                    }
                })
                .collect()
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct State {
    floors: [BTreeSet<Item>; 4],
    elevator: usize,
}

impl State {
    fn new(floors: &[Vec<Item>]) -> Self {
        Self {
            floors: floors
                .into_iter()
                .map(|v| v.into_iter().cloned().collect())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap(),
            elevator: 0,
        }
    }

    fn select1(&self) -> HashSet<BTreeSet<Item>> {
        let mut ret = HashSet::default();
        for e in &self.floors[self.elevator] {
            let mut s = BTreeSet::new();
            s.insert(e.clone());
            ret.insert(s);
        }
        ret
    }

    fn select2(&self) -> HashSet<BTreeSet<Item>> {
        fn is_safe(i1: &Item, i2: &Item) -> bool {
            match (i1, i2) {
                (Item::Microchip(t1), Item::Generator(t2)) => t1 == t2,
                (Item::Generator(t1), Item::Microchip(t2)) => t1 == t2,
                _ => true,
            }
        }
        let mut ret = HashSet::default();

        for e1 in &self.floors[self.elevator] {
            for e2 in &self.floors[self.elevator] {
                if e1 != e2 && is_safe(e1, e2) {
                    let mut s = BTreeSet::new();
                    s.insert(e1.clone());
                    s.insert(e2.clone());
                    ret.insert(s);
                }
            }
        }

        ret
    }

    fn possible_items_to_take(&self) -> HashSet<BTreeSet<Item>> {
        let mut ret = self.select1();
        ret.extend(self.select2());
        ret
    }

    fn possible_target_floors(&self) -> Vec<usize> {
        if self.elevator == 0 {
            return vec![1];
        } else if self.elevator == self.floors.len() - 1 {
            return vec![self.elevator - 1];
        } else {
            return vec![self.elevator - 1, self.elevator + 1];
        }
    }

    fn floor_is_safe(floor: &BTreeSet<Item>) -> bool {
        let generators: HashSet<String> = floor
            .iter()
            .flat_map(|i| match i {
                Item::Generator(t) => Some(t.clone()),
                Item::Microchip(_) => None,
            })
            .collect();
        let chips: HashSet<String> = floor
            .iter()
            .flat_map(|i| match i {
                Item::Generator(_) => None,
                Item::Microchip(t) => Some(t.clone()),
            })
            .collect();
        let unshielded_chips: HashSet<String> = &chips - &generators;
        let is_unsafe = !generators.is_empty() && !unshielded_chips.is_empty();
        !is_unsafe
    }

    fn next_valid_states(&self) -> HashSet<Self> {
        let mut ret = HashSet::default();
        for floor in self.possible_target_floors() {
            for items in self.possible_items_to_take() {
                let mut next = self.clone();
                let tmp = &next.floors[next.elevator] - &items;
                next.floors[next.elevator] = tmp;
                if !Self::floor_is_safe(&next.floors[next.elevator]) {
                    continue;
                }
                for i in items {
                    next.floors[floor].insert(i);
                }
                next.elevator = floor;
                if !Self::floor_is_safe(&next.floors[next.elevator]) {
                    continue;
                }
                ret.insert(next);
            }
        }
        ret
    }

    fn is_final(&self) -> bool {
        self.floors[0].is_empty() && self.floors[1].is_empty() && self.floors[2].is_empty()
    }
}

fn find(start: State) -> usize {
    let mut seen: HashSet<State> = HashSet::default();
    let mut current: HashSet<State> = HashSet::default();
    current.insert(start);

    let mut i = 0;
    loop {
        let next: HashSet<State> = current
            .iter()
            .par_bridge()
            .flat_map_iter(|s| s.next_valid_states().into_iter())
            .collect();
        current = Default::default();
        for s in next {
            if !seen.contains(&s) {
                if s.is_final() {
                    return i + 1;
                }
                seen.insert(s.clone());
                current.insert(s);
            }
        }
        i += 1;
    }
}

fn main() {
    let floors = parse();
    let mut state = State::new(&floors);

    println!("{}", find(state.clone()));

    state.floors[0].insert(Item::Generator("elerium".to_owned()));
    state.floors[0].insert(Item::Microchip("elerium".to_owned()));
    state.floors[0].insert(Item::Generator("dilithium".to_owned()));
    state.floors[0].insert(Item::Microchip("dilithium".to_owned()));
    println!("{}", find(state.clone()));
}
