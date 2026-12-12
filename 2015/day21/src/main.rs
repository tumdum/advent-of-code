use std::{
    io::{stdin, stdout},
    ops::Range,
};

#[derive(Debug, Clone, Copy)]
struct Item {
    cost: i32,
    dmg: i32,
    arm: i32,
}

const WEAPONS: [Item; 5] = [
    Item {
        cost: 8,
        dmg: 4,
        arm: 0,
    },
    Item {
        cost: 10,
        dmg: 5,
        arm: 0,
    },
    Item {
        cost: 25,
        dmg: 6,
        arm: 0,
    },
    Item {
        cost: 40,
        dmg: 7,
        arm: 0,
    },
    Item {
        cost: 74,
        dmg: 8,
        arm: 0,
    },
];

const ARMOR: [Item; 5] = [
    Item {
        cost: 13,
        dmg: 0,
        arm: 1,
    },
    Item {
        cost: 31,
        dmg: 0,
        arm: 2,
    },
    Item {
        cost: 53,
        dmg: 0,
        arm: 3,
    },
    Item {
        cost: 75,
        dmg: 0,
        arm: 4,
    },
    Item {
        cost: 102,
        dmg: 0,
        arm: 5,
    },
];

const RINGS: [Item; 6] = [
    Item {
        cost: 25,
        dmg: 1,
        arm: 0,
    },
    Item {
        cost: 50,
        dmg: 2,
        arm: 0,
    },
    Item {
        cost: 100,
        dmg: 3,
        arm: 0,
    },
    Item {
        cost: 20,
        dmg: 0,
        arm: 1,
    },
    Item {
        cost: 40,
        dmg: 0,
        arm: 2,
    },
    Item {
        cost: 80,
        dmg: 0,
        arm: 3,
    },
];

fn select(items: &[Item], range: Range<usize>) -> Vec<Vec<Item>> {
    let mut ret = vec![];
    for n in range {
        let mut tmp = select_n(items, n);
        ret.append(&mut tmp);
    }
    ret
}

fn select_n(items: &[Item], n: usize) -> Vec<Vec<Item>> {
    if n == 0 {
        return vec![vec![]];
    }
    if n == 1 {
        return items.iter().map(|i| vec![*i]).collect();
    }
    let mut ret = vec![];
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let e = rest.remove(i);
        let mut rest = select_n(&rest, n - 1);
        for es in &mut rest {
            es.push(e);
        }
        ret.append(&mut rest);
    }
    return ret;
}

fn main() {
    let lines: Result<_, _> = stdin().lines().collect();
    let lines: Vec<String> = lines.unwrap();
    let hp: i32 = lines[0].split(": ").nth(1).unwrap().parse().unwrap();
    let dmg: i32 = lines[1].split(": ").nth(1).unwrap().parse().unwrap();
    let arm: i32 = lines[2].split(": ").nth(1).unwrap().parse().unwrap();
    dbg!((hp, dmg, arm));

    let weapons = select_n(&WEAPONS, 1);
    let armor = select(&ARMOR, 0..2);
    let rings = select(&RINGS, 0..3);
    println!("{} {} {}", weapons.len(), armor.len(), rings.len());

    dbg!(fight(12, 7, 2, 8, 5, 5));

    let mut win_costs = vec![];
    let mut lose_costs = vec![];

    for w in &weapons {
        for a in &armor {
            for r in &rings {
                let mut items = vec![];
                items.extend_from_slice(&w);
                items.extend_from_slice(&a);
                items.extend_from_slice(&r);
                let pdmg = items.iter().map(|i| i.dmg).sum();
                let parm = items.iter().map(|i| i.arm).sum();
                let cost: i32 = items.iter().map(|i| i.cost).sum();
                let player_wins = fight(hp, dmg, arm, 100, pdmg, parm);
                if player_wins {
                    win_costs.push(cost);
                } else {
                    lose_costs.push(cost)
                }
            }
        }
    }

    println!("{}", win_costs.iter().min().unwrap());
    println!("{}", lose_costs.iter().max().unwrap());
}

fn fight(mut bhp: i32, bdmg: i32, barm: i32, mut php: i32, pdmg: i32, parm: i32) -> bool {
    let mut player = true;
    while bhp > 0 && php > 0 {
        if player {
            let d = (pdmg - barm).max(1);
            bhp -= d;
            dbg!(bhp);
        } else {
            let d = (bdmg - parm).max(1);
            php -= d;
            dbg!(php);
        }
        player = !player;
    }
    php > 0
}
