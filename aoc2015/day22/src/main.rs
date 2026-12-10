use std::{cmp::Reverse, collections::BinaryHeap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Spell {
    cost: i32,
    effect: Effect,
    name: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Effect {
    Quick {
        dmg: i32,
        heal: i32,
    },
    Long {
        dur: u32,
        dmg: i32,
        arm: i32,
        mana_regen: i32,
    },
}

const SPELLS: [Spell; 5] = [
    Spell {
        cost: 53,
        effect: Effect::Quick { dmg: 4, heal: 0 },
        name: "Magic Missile",
    },
    Spell {
        cost: 73,
        effect: Effect::Quick { dmg: 2, heal: 2 },
        name: "Drain",
    },
    Spell {
        cost: 113,
        effect: Effect::Long {
            dur: 6,
            dmg: 0,
            arm: 7,
            mana_regen: 0,
        },
        name: "Shield",
    },
    Spell {
        cost: 173,
        effect: Effect::Long {
            dur: 6,
            dmg: 3,
            arm: 0,
            mana_regen: 0,
        },
        name: "Poison",
    },
    Spell {
        cost: 229,
        effect: Effect::Long {
            dur: 5,
            dmg: 0,
            arm: 0,
            mana_regen: 101,
        },
        name: "Recharge",
    },
];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ActiveEffect {
    spell: Spell,
    remaining: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Player {
    hp: i32,
    mana: i32,
    effects: Vec<ActiveEffect>,
}
impl Player {
    fn arm(&self) -> i32 {
        self.effects
            .iter()
            .map(|active| match active.spell.effect {
                Effect::Long { arm, .. } => arm,
                Effect::Quick { .. } => unreachable!(),
            })
            .sum()
    }

    fn apply_effects(&mut self, boss_hp: &mut i32, hp_drain: i32) -> bool {
        self.hp -= hp_drain;
        if self.hp <= 0 {
            return false;
        }
        self.effects.retain_mut(|active| {
            let Effect::Long {
                dmg, mana_regen, ..
            } = active.spell.effect
            else {
                unreachable!()
            };
            self.mana += mana_regen;
            *boss_hp -= dmg;
            active.remaining -= 1;
            active.remaining > 0
        });
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Game {
    player_spent: i32,
    player: Player,
    boss_hp: i32,
    boss_dmg: i32,
}

impl Game {
    fn apply_effects(&mut self, hp_drain: i32) -> bool {
        self.player.apply_effects(&mut self.boss_hp, hp_drain)
    }

    fn player_action(&self, spell: Spell) -> Option<Self> {
        if self.player.mana < spell.cost || self.player.effects.iter().any(|e| e.spell == spell) {
            return None;
        }

        let mut next = self.clone();
        next.player_spent += spell.cost;
        next.player.mana -= spell.cost;

        match spell.effect {
            Effect::Quick { dmg, heal } => {
                next.boss_hp -= dmg;
                next.player.hp += heal;
            }
            Effect::Long { dur, .. } => next.player.effects.push(ActiveEffect {
                spell,
                remaining: dur,
            }),
        }

        Some(next)
    }

    fn boss_turn(&self) -> Self {
        let mut g = self.clone();
        g.apply_effects(0);
        if g.boss_hp <= 0 {
            return g;
        }
        let p_arm = g.player.arm();
        let dmg = (self.boss_dmg - p_arm).max(1);
        g.player.hp -= dmg;

        g
    }

    #[cfg(test)]
    fn run_player_spells(&self, spells: &[Spell]) -> Game {
        let mut g = self.clone();
        for &spell in spells {
            g.apply_effects(0);
            if g.boss_hp <= 0 {
                break;
            }
            g = g.player_action(spell).unwrap();
            if g.boss_hp <= 0 {
                break;
            }
            g = g.boss_turn();
            if g.boss_hp <= 0 || g.player.hp <= 0 {
                break;
            }
        }
        g
    }
}

fn main() {
    let g = Game {
        player_spent: 0,
        player: Player {
            hp: 50,
            mana: 500,
            effects: vec![],
        },
        boss_hp: 51,
        boss_dmg: 9,
    };

    println!("{}", search(g.clone(), 0).player_spent);
    println!("{}", search(g, 1).player_spent);
}

fn search(g: Game, hp_drain: i32) -> Game {
    let mut to_do = BinaryHeap::new();
    to_do.push(Reverse(g));

    while let Some(Reverse(mut g)) = to_do.pop() {
        if g.boss_hp > 0 {
            let player_survived = g.apply_effects(hp_drain);
            if !player_survived {
                continue;
            }
        }
        if g.boss_hp <= 0 {
            return g;
        }
        for spell in SPELLS {
            if let Some(mut next) = g.player_action(spell) {
                if next.boss_hp > 0 {
                    next = next.boss_turn();
                }
                if next.player.hp > 0 {
                    to_do.push(Reverse(next));
                }
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn least_mana_for_puzzle_input() {
        let g = Game {
            player_spent: 0,
            player: Player {
                hp: 50,
                mana: 500,
                effects: vec![],
            },
            boss_hp: 51,
            boss_dmg: 9,
        };
        let win = search(g, 0);
        assert!(win.boss_hp <= 0);
        assert_eq!(win.player_spent, 900);
    }

    #[test]
    fn test_example1() {
        let (missile, poison) = (0, 3);

        let g = Game {
            player_spent: 0,
            player: Player {
                hp: 10,
                mana: 250,
                effects: vec![],
            },
            boss_hp: 13,
            boss_dmg: 8,
        };

        let spells = [SPELLS[poison], SPELLS[missile]];
        let last = dbg!(g.run_player_spells(&spells));
        let expected = Game {
            player_spent: 226,
            player: Player {
                hp: 2,
                mana: 24,
                effects: vec![ActiveEffect {
                    spell: SPELLS[poison],
                    remaining: 3,
                }],
            },
            boss_hp: 0,
            boss_dmg: 8,
        };
        assert_eq!(expected, last);
    }

    #[test]
    fn test_example2() {
        let (missile, drain, shield, poison, recharge) = (0, 1, 2, 3, 4);

        let g = Game {
            player_spent: 0,
            player: Player {
                hp: 10,
                mana: 250,
                effects: vec![],
            },
            boss_hp: 14,
            boss_dmg: 8,
        };
        let spells = [
            SPELLS[recharge],
            SPELLS[shield],
            SPELLS[drain],
            SPELLS[poison],
            SPELLS[missile],
        ];
        let last = dbg!(g.run_player_spells(&spells));
        let expected = Game {
            player_spent: 641,
            player: Player {
                hp: 1,
                mana: 114,
                effects: vec![ActiveEffect {
                    spell: SPELLS[poison],
                    remaining: 3,
                }],
            },
            boss_hp: -1,
            boss_dmg: 8,
        };
        assert_eq!(expected, last);
    }
}
