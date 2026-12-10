fn layers(input: &str, size: usize) -> Vec<Vec<char>> {
    input.chars().collect::<Vec<char>>().chunks(size).map(|c| c.iter().cloned().collect()).collect()
}

fn count(s: &[char], e: char) -> usize {
    s.iter().filter(|&&c| c == e).count()
}

fn merge(layers: &[Vec<char>]) -> Vec<char> {
    (0..layers[0].len())
        .map(|i| layers.iter().find(|l| l[i] != '2').unwrap()[i])
        .collect()
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let layers = layers(input.trim(), 25*6);

    let min = layers.iter().min_by_key(|s| count(&s, '0')).unwrap();
    println!("{}\n", count(&min, '1') * count(&min, '2'));

    for row in merge(&layers).chunks(25) {
        for c in row {
            print!("{}", if *c == '0' { ' ' } else { '#' });
        }
        println!();
    }
}

#[test]
fn layers_test() {
    assert_eq!(vec![
        "123456".chars().collect::<Vec<_>>(),
        "789012".chars().collect::<Vec<_>>()],
               layers("123456789012", 6));
}

#[test]
fn merge_test() {
    let img = merge(&layers("0222112222120000", 2*2));
    assert_eq!(vec!['0','1','1','0'], img);
}
