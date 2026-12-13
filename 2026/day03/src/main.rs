use std::{fs, println};
use day03::calc_rectangle;

const FILE_NAME: &str = "puzzle.txt";

fn main() {
    let content =
        fs::read_to_string(format!("resources/{}", FILE_NAME)).expect("Valid file content");
    let grid: Vec<Vec<char>> = content
        .lines()
        .map(|col| col.chars().collect::<Vec<char>>())
        .collect();
    //println!("{:?}", grid);

    let mut number_rectangles = 0;

    for (idx_row, row) in grid.iter().enumerate() {
        for (idx_col, _) in row.iter().enumerate() {
            if grid[idx_row][idx_col] == '#' {
                number_rectangles += calc_rectangle(&grid, idx_row, idx_col);
            }
        }
    }
    println!("{}", number_rectangles);
}
