use std::assert_eq;

use day02::{get_distance_between_two_chars, rearrange_for_longest_distance};

#[test]
fn test_get_distance_between_two_chars_happy_path() {
    assert_eq!(get_distance_between_two_chars(&'r', &'b'), 4, "happy path");
}

#[test]
fn test_get_distance_between_two_chars_overflow() {
    assert_eq!(get_distance_between_two_chars(&'b', &'r'), 2, "testing the overflow");
}

#[test]
fn test_rearrange_for_longest_distance() {
    assert_eq!(rearrange_for_longest_distance("vrvbvg"), "rvvvbg")
}
