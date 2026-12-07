use std::assert_eq;

use day02::get_distance_between_two_chars;

#[test]
fn test_get_distance_between_two_chars_happy_path() {
    assert_eq!(get_distance_between_two_chars(&'r', &'b'), 4, "happy path");
}

#[test]
fn test_get_distance_between_two_chars_overflow() {
    assert_eq!(get_distance_between_two_chars(&'b', &'r'), 2, "testing the overflow");
}
