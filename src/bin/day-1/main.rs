use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    println!("Hello Day 1!\n");

    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let input = fs::read_to_string(&path).expect(format!("Can not read {}", &path).as_str());

    let mut map = HashMap::<u32, usize>::new();

    for num in input.split('\n').filter(|row| !row.trim().is_empty()) {
        map.entry(num.trim().parse().expect("parse int"))
            .and_modify(|count| (*count) += 1)
            .or_insert(1);
    }

    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by_key(|entry| entry.1);

    let (first, second, third) = (
        entries.pop().expect("First entry").0,
        entries.pop().expect("Second entry").0,
        entries.pop().expect("Third entry").0,
    );

    let total = first * second * third;

    println!("Total: {}", total);

    entries.reverse();

    let (last, second, third) = (
        entries.pop().expect("First entry").0,
        entries.pop().expect("Second entry").0,
        entries.pop().expect("Third entry").0,
    );

    let total = last * second * third;

    println!("Rev Total: {}", total);
}
