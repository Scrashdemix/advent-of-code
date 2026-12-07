use std::fs;

fn main() -> std::io::Result<()> {
    let contents: String = fs::read_to_string("resources/example.txt")?;
    let res = parse_contents(&contents);
    let mut pointer = 50;
    let mut counter = 0;
    for instruction in res {
        let (dir, value) = instruction;
        if dir == "L" {
            pointer -= value;
        } else if dir == "R" {
            pointer += value;
        }

        if pointer < 0 {
            counter += (-pointer - 1) / 100 + 1;
            pointer = pointer.rem_euclid(100);
        } else if pointer >= 100 {
            counter += pointer / 100;
            pointer = pointer % 100;
        } else if pointer == 0 {
            counter += 1;
        }
        println!("Direction: {}, Value: {}, Pointer: {}, Counter: {}", dir, value, pointer, counter);
    }
    println!("Final counter value: {}", counter);
    Ok(())
}

fn parse_contents(content: &str) -> Vec<(String, i32)> {
    content.lines()
        .map(|line| {
            let dir: String = line.chars().next().unwrap().to_string();
            let value: i32 = line[1..].parse().unwrap();
            (dir, value)
        })
        .collect()
}
