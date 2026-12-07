pub fn get_distance_between_two_chars(start: &char, end: &char) -> i32 {
    const WAYPOINT_ORDER: &str = "roygbv";
    let idx_start = WAYPOINT_ORDER.find(*start).expect("Char should be in the plan");
    let mut idx_end = WAYPOINT_ORDER.find(*end).expect("Char should be in the plan");

    if idx_end <= idx_start {
        idx_end += WAYPOINT_ORDER.len();
    }
    //print!("start: {}, end: {}", idx_start, idx_end);
    return (idx_end - idx_start).try_into().unwrap();
}
