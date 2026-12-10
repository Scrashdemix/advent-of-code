use std::println;

pub const WAYPOINT_ORDER: &str = "roygbv";

pub fn get_distance_between_two_chars(start: &char, end: &char) -> i32 {
    let idx_start = WAYPOINT_ORDER.find(*start).expect("Char should be in the plan");
    let mut idx_end = WAYPOINT_ORDER.find(*end).expect("Char should be in the plan");

    if idx_end <= idx_start {
        idx_end += WAYPOINT_ORDER.len();
    }
    //print!("start: {}, end: {}", idx_start, idx_end);
    return (idx_end - idx_start).try_into().unwrap();
}

pub fn rearrange_for_longest_distance(instruction_set: &str) -> String {
    let mut ordered_waypoint_desc: String = WAYPOINT_ORDER[1..].chars().rev().collect();
    ordered_waypoint_desc.insert(0, WAYPOINT_ORDER.chars().nth(0).unwrap());
    
    let mut result: Vec<char> = instruction_set.chars().collect::<Vec<char>>();
    result.sort_by(
        |a, b| ordered_waypoint_desc.find(*a).cmp(&ordered_waypoint_desc.find(*b))
        );
    result.into_iter().collect()
}
