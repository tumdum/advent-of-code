mod intcode;

use itertools::Itertools;

use std::io::Read;

fn main() {
    /*
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    */
    let input = include_str!("../input");
    let prog = intcode::parse_from_str(&input);

    let commands = r"east
take sand
west
west
north
east
take fixed point
west
take wreath
north
north
take spool of cat6
south
south
south
east
south
take ornament
north
west
south
south
take candy cane
north
east
east
east
take space law space brochure
south
take fuel cell
south
inv";
    let items = &["sand", "fixed point", "wreath", "spool of cat6", "ornament",
        "candy cane", "space law space brochure", "fuel cell"];
    let drop = items.iter()
        .map(|s| format!("drop {}", s))
        .intersperse("\n".into())
        .flat_map(|s| s.chars().collect::<Vec<_>>())
        .collect::<String>();

    let commands = format!("{}\n{}\ninv", commands, drop);
    for n in 1..5 {
        for perm in items.iter().permutations(n) {
            println!("perm: {:?}", perm);
            let mut commands = commands.clone();
            for p in perm {
                commands = format!("{}\ntake {}", commands, p);
            }
            commands = format!("{}\ninv\nwest\n", commands);
            println!("{}", commands);
            let mut commands = commands.chars();
            let mut c = std::io::stdin().bytes();

            let input = move || { 
                commands.next().map(|i| i as intcode::Word)
                /*
                match c.next().map(|r| r.ok()) {
                    Some(Some(b)) => Some(b as i128),
                    _ => None,
                }
                */
            };
            let output = move |v: &intcode::Word| {
                print!("{}", *v as u8 as char);
            };
            let p = intcode::Program::new(&prog);
            intcode::run_internal(p, input, output);
        }
    }
}

