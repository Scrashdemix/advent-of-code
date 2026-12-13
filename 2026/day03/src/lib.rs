/**
 * Calculates the number of rectangles the '#' (tree) is the upper left corner for
 * row and col are the indexes of the '#' (tree)
 */
pub fn calc_rectangle(grid: &Vec<Vec<char>>, row: usize, col: usize) -> i32 {
    let mut number_rect = 0;
    for distance in 1..grid[row].len()-col {
        if row + distance >= grid.len() || col + distance >= grid.len() {
            continue;
        }

        if grid[row][col + distance] == '#'
            && grid[row + distance][col] == '#'
            && grid[row + distance][col + distance] == '#'
        {
            number_rect += 1;
        }
    }
    return number_rect;
}
