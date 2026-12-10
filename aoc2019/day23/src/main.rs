mod intcode;

use std::collections::VecDeque;
use std::thread;
use std::cell::RefCell;
use std::sync::{Arc,Mutex};

fn last_two(vv: &mut VecDeque<intcode::Word>) -> Option<(intcode::Word, intcode::Word)> {
    let l = (vv.len() / 2) * 2;
    let v : Vec<intcode::Word> = vv.iter().skip(l-2).take(2).cloned().collect();
    if v.len() != 2 { return None; }
    (0..l).for_each(|_| { vv.pop_front(); });
    Some((v[0], v[1]))
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let prog = intcode::parse_from_str(&input);

    let mut inputs : Arc<Vec<Mutex<VecDeque<intcode::Word>>>> = Arc::new((0..260).map(|_| Mutex::new(VecDeque::new())).collect());
    let mut outputs : Arc<Vec<Mutex<VecDeque<intcode::Word>>>> = Arc::new((0..260).map(|_| Mutex::new(VecDeque::new())).collect());

    let mut threads = vec![];
    for i in 0..50 {
        inputs[i].lock().unwrap().push_back(i as intcode::Word);
    }

    for i in 0..50 {
        let inp = inputs.clone();
        let input = move || { inp[i].lock().unwrap().pop_front().or(Some(-1)) };
        let inp = inputs.clone();
        let out = outputs.clone();
        let output = move |v: &intcode::Word| {
            let mut g = out[i].lock().unwrap();
            g.push_back(*v);
            if g.len() == 3 {
                let dest = g.pop_front().unwrap();
                let x = g.pop_front().unwrap();
                let y = g.pop_front().unwrap();
                std::mem::drop(g);
                let mut g = inp[dest as usize].lock().unwrap();
                g.extend(&[x, y]);
            }
        };
        let p = intcode::Program::new(&prog);
        threads.push(thread::spawn(
            move || { intcode::run_internal(p, input, output); }));
    }

    let mut first = true;
    let mut prev = None;
    let mut prev_y = 0;

    threads.push(thread::spawn(move || {
        loop {
            let ten_millis = std::time::Duration::from_millis(200);
            std::thread::sleep(ten_millis);
            let mut g = inputs[255].lock().unwrap();
            if first && g.len() >= 2 {
                println!("part a: {}", g.get(1).unwrap());
                first = false;
            }
            prev = last_two(&mut g);
            let all_empty =
                inputs.iter().take(50).all(|q| q.lock().unwrap().is_empty());
            if all_empty {
                inputs[0].lock().unwrap().push_back(prev.unwrap().0);
                inputs[0].lock().unwrap().push_back(prev.unwrap().1);
                let y = prev.unwrap().1;
                if prev_y == y {
                    println!("part b: {}", prev.unwrap().1);
                    std::process::exit(0);
                }
                prev_y = y;
            }
        };
    }));

    for t in threads { t.join(); }
}
