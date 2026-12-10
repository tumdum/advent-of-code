fn sum(v: &serde_json::Value) -> i64 {
    use serde_json::Value::*;
    match v {
        Number(n) => n.as_i64().unwrap(),
        Array(a) => a.iter().map(sum).sum(),
        Object(o) => o.values().map(sum).sum(),
        _ => 0,
    }
}

fn sum_ignore_red(v: &serde_json::Value) -> i64 {
    use serde_json::Value::*;
    match v {
        Number(n) => n.as_i64().unwrap(),
        Array(a) => a.iter().map(sum_ignore_red).sum(),
        Object(o) => o.values()
            .find(|k| k == &"red")
            .map_or_else(||o.values().map(sum_ignore_red).sum(), |_|0),
        _ => 0,
    }
}

fn main() {
    let v = serde_json::from_reader(std::io::stdin()).unwrap();
    println!("{:?}", sum(&v));
    println!("{:?}", sum_ignore_red(&v));
}
