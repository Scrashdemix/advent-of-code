use std::{fs, println};

use day02::{get_distance_between_two_chars, rearrange_for_longest_distance};

fn main() {
    //let file_name = "resources/example.txt";
    let file_name = "resources/puzzle.txt";

    const NEW_LINE_CHAR: &str = "\n";

    let instructions = fs::read_to_string(file_name).expect("Valid instructions");
    let instruction_list: Vec<&str> = {
        instructions.split(NEW_LINE_CHAR).collect()
    };

    for instruction_set in instruction_list {
        let ordered_instructions = rearrange_for_longest_distance(instruction_set);
        println!("{}", calc_distance(&ordered_instructions))
    }

    //println!("{:?}", instruction_list);
}

fn calc_distance(instruction_set: &str) -> i32 {
    let mut current_waypoint = 'r';
    let mut distance = 0;
    for c in instruction_set.chars().into_iter() {
        distance += get_distance_between_two_chars(&current_waypoint, &c);
        current_waypoint = c;
    };
    distance
}
