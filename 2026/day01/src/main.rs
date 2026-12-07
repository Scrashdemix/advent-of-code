use std::{collections::HashMap, fs, println};

fn main() {
    let file_name = "resources/puzzle.txt";
    //let file_name = "resources/example.txt";

    let numbers: Vec<i32> = fs::read_to_string(file_name)
        .expect("Should be a file")
        .split_whitespace()
        .map(|x| x.parse::<i32>().expect("Valid i32 number"))
        .collect();
    //println!("{:?}", numbers);
    let result_map = numbers.iter()
        .fold(HashMap::new(), |mut map, &x| {
            *map.entry(x).or_insert(0) += 1;
            map
        });

    let mut entries: Vec<_> = result_map.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    let result_map: HashMap<_, _> = entries.into_iter().take(3).collect();
    
    println!("{:?}", result_map);

    let result: i32 = result_map.keys().product();

    println!("{:?}", result);
}
