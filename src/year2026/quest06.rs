use ahash::{HashMap, HashMapExt, HashSet, HashSetExt};

pub fn part1(input: &str) -> usize {
    let records = create_records(input);
    let mut seen = HashSet::with_capacity(100);
    traverse_records(&records, &mut seen, b"NULL");
    seen.len() - 1
}

pub fn part2(input: &str) -> usize {
    let records = create_reverse_records(input);
    let mut seen = HashSet::with_capacity(1000);
    traverse_records(&records, &mut seen, b"NULL");
    seen.len() - 1
}

pub fn part3(input: &str) -> usize {
    let records = create_reverse_records(input);
    let mut seen = HashSet::with_capacity(2000);
    let mut counter = HashMap::with_capacity(2000);
    for start in [b"NULLv1".as_slice(), &b"NULLv2".as_slice(), &b"NULLv3".as_slice()] {
        seen.clear();
        traverse_records(&records, &mut seen, start);
        for &item in &seen {
            *counter.entry(item).or_insert(0) += 1;
        }
    }
    counter.values().filter(|&&c| c >= 2).count()
}

fn create_records(input: &str) -> HashMap<&[u8], Vec<&[u8]>> {
    let mut records = HashMap::with_capacity(100);    
    for line in input.lines() {
        let line = line.as_bytes();
        let (item, ingredients) = line.split_once(|&c| c == b':').unwrap();
        let ingredients: Vec<_> = ingredients.split(|&c| c == b',').collect();
        records.insert(item, ingredients);
    }
    records
}

fn create_reverse_records(input: &str) -> HashMap<&[u8], Vec<&[u8]>> { 
    let mut records: HashMap<&[u8], Vec<&[u8]>> = HashMap::with_capacity(100);    
    for line in input.lines() {
        let line = line.as_bytes();
        let (item, ingredients) = line.split_once(|&c| c == b':').unwrap();
        for ingredient in ingredients.split(|&c| c == b',') {
            records.entry(ingredient).or_default().push(item);
        }
    }
    records
}

fn traverse_records<'a>(records: &HashMap<&'a [u8], Vec<&'a [u8]>>, seen: &mut HashSet<&'a [u8]>, node: &'a [u8]) {
    if !seen.insert(node) {
        return;
    }
    if let Some(nexts) = records.get(node) {
        for next in nexts {
            traverse_records(records, seen, next)
        }
    }
}