use std::io;
use std::fs;
use std::io::BufRead;
use std::path;

const debug: bool = false;

fn main() {

    let file = open_file("./input").expect("The input file to be opened");

    // Reads the file lines into a char vector for each line
    let forest: Vec<Vec<char>> = read_lines(file)
        .map_while(Result::ok)
        .map(|line| line.chars().collect())
        .collect();

    // Assumed a perfect grid, its not that much harder to split it out but I know the file is perfect square anyway
    let line_count = forest.len();
    let mut square_count = 0;

    // For each line in the forest
    for (forest_index_y, line) in forest.iter().enumerate() {
        // If this is the last line, no point continuing
        if forest_index_y == line_count {
            dbg!("skipping last line");
            break;
        }

        // For each spot in the line
        for (forest_index_x, spot) in line.iter().enumerate() {
            // If we're at the end of the line, no point continuing
            if forest_index_x == line_count {
                dbg!("skipping last col");
                break;
            }     

            // Compute the maximum square size from the current position to the bottom or right edge of the forest
            let max_size_y = line_count-forest_index_y;
            let max_size_x = line_count-forest_index_x;
            let max_size = max_size_y.min(max_size_x);

            // Break early if the starting tile isn't a tree, no point continuing
            if spot != &'#' {
                continue;
            }

            // For each square size, starting at the current square we're at
            // This avoids any double counting as we're only looking down and right
            for size in 1..max_size {
                // Part 2 intercept, this handles rotated squares specifically
                // We only need to do it when hunting within the biggest aligned square
                if size == max_size-1 {
                    square_count += check_rotated_squares(&forest, forest_index_x, forest_index_y);
                }

                // Back to part 1 code for aligned squares
                // Check each corner, falling out when one corner isn't a tree
                let tr = forest[forest_index_y + size][forest_index_x];
                if tr != '#' {
                    continue;
                }

                let bl = forest[forest_index_y][forest_index_x+size];
                if bl != '#' { 
                    continue;
                }

                let br = forest[forest_index_y + size][forest_index_x + size];
                if br != '#' {
                    continue;
                }

                // All corners are trees, therefore we have a square
                square_count += 1;
            }
        }
    }

    println!("{}", square_count);
}

fn check_rotated_squares(
    forest: &[Vec<char>],
    x: usize,
    y: usize) -> usize {
    // We have the look-ahead window, any off-axis square that exists must start in this window
    // But the bottom left and right corners might be outside it
    let window = get_sub_grid(&forest, x, y, forest.len() - x, forest.len() - y);

    if debug {
        print_window(window.clone());
    }

    let mut rotated_count = 0;

    // First we find where the diagonal downhill edges exist
    for (window_index_y, line) in window.iter().enumerate() {
        for (window_index_x, window_cell) in line.iter().enumerate() {
            // Skip the rest of the first row and first column, these aren't rotated squares
            // So we only look at cases where a diagonal appears
            if window_index_x == 0 || window_index_y == 0 {
                continue;
            }
            
            // if the current cell is a hash, we have our diagonal downhill edge
            // It is a diagnonal downhill as we skipped the non-diagonals above
            if *window_cell == '#' {
                // Convert the cell back to the main grids location
                let main_grid_x = x + window_index_x;
                let main_grid_y = y + window_index_y;

                // Next we can calculate the other 2 potential cells for the rotated square
                // Bottom left is 
                // X coord = starting tree's X coord minus the Top right tree's Y coord
                // Y coord = starting tree's Y coord plus the Top right tree's X coord

                // If the tree ends up outside the grid, its not valid, continue
                // Saturating_sub here tripped me up when the clamped subtraction still landed on a tree
                // and counted it incorrectly.
                let Some(bl_x) = x.checked_sub(window_index_y) else {
                    continue;
                };
                let bl_y = y + window_index_x;

                // Next we can calculate the other 2 potential cells for the rotated square
                // Bottom right is 
                // X coord = Top Right tree's X coord in the main grid minus the Top right tree's Y coord in the window grid
                // Y coord = Top Right tree's Y coord in the main grid plus the Top right tree's X coord in the window grid
                let Some(br_x) = main_grid_x.checked_sub(window_index_y) else {
                    continue;
                };
                let br_y = main_grid_y + window_index_x;

                // If any of the coords fall outside the grid on the positive axis then its not valid
                // I don't think I need to check all of these, but for safety might as well
                if br_x >= forest.len() || br_y >= forest.len() || bl_x >= forest.len() || bl_y >= forest.len() {
                    continue;
                }                    

                if forest[bl_y][bl_x] == '#' 
                    && forest[br_y][br_x] == '#' {
                        rotated_count += 1;
                    }
            }
        }
    }

    return rotated_count;
}

// Creates a window covering the grid without coying the grid
// This allows us to check its outer bounds without caring what is in the middle
//
// Correction Part 2:
// I decided that the window function wasn't really needed for part 1, but was helpful for understanding the problem
// It became more useful in part 2 though, where not having to swamp through the mess of maths
// With coordinate translation in the main grid 4 for loops deep was helpful
// I have also made the window x and y sizes variable from each other as part 2
// needed to look further than a perfect square to find potential matches
fn get_sub_grid (
    grid: &[Vec<char>], 
    x: usize, 
    y: usize, 
    size_x: usize,
    size_y: usize) -> Vec<&[char]> {
        grid[y..y + size_y]
            .iter()
            .map(|row| &row[x..x + size_x])
            .collect()
    }

// Prints the window vector out to the screen to see what's in scope
fn print_window(window: Vec<&[char]>) {
    for row in window {
        for ch in row {
            print!("{ch}");
        }
        println!();
    }

    println!();
}


fn read_lines(buffer: io::BufReader<fs::File>) -> io::Lines<io::BufReader<fs::File>> {
    return buffer.lines();
}

fn open_file(path: impl AsRef<path::Path>) -> io::Result<io::BufReader<fs::File>> {
    let file = fs::File::open(path)?;
    return Ok(io::BufReader::new(file));
}

