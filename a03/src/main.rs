use std::io;
use std::fs;
use std::io::BufRead;
use std::path;

fn main() {

    // Input file length, assumed the line length matches
    // I'd also count the lines as it comes in, but I've already copied the efficient file reading from a01
    const line_count: usize = 141;
    let file = open_file("./input").expect("The input file to be opened");

    // Forrest array, bool true/false because we don't expect anything to be other than empty or tree
    let mut forrest = [['.'; line_count]; line_count];

    let mut square_count = 0;

    // read the file into lines, then populate the forrest arrays with the state
    for (line_number, line) in read_lines(file).map_while(Result::ok).enumerate() {
        // Just a quick check to assert my assumption above
        if line.len() != line_count {
            panic!("Line length doesn't match line count!");
        }

        let chars: Vec<_> = line.chars().collect();
        for (index, space) in chars.iter().enumerate() {
            if space == &'#' {
                forrest[line_number][index] = '#';
            } else if space == &'.' {
                // no-op
            } else {
                panic!("Unknown entity is occupying a spot in the forrest, is it alien?!");
            }
        }
    }

    // For each line in the forrest
    for (line_num, line) in forrest.iter().enumerate() {
        // If this is the last line, no point continuing
        if line_num == line_count {
            dbg!("skipping last line");
            break;
        }

        // For each spot in the line
        for (coord, entry) in line.iter().enumerate() {
            // If we're at the end of the line, no point continuing
            if coord == line_count {
                dbg!("skipping last col");
                break;
            }     

            // Compute the maximum square size from the current position to the bottom or right edge of the forrest
            let max_size_y = line_count-line_num;
            let max_size_x = line_count-coord;
            let max_size = max_size_y.min(max_size_x);

            // Break early if the starting tile isn't a tree, no point continuing
            if entry != &'#' {
                continue;
            }

            // For each square size, starting at the current square we're at
            // This avoids any double counting as we're only looking down and right
            for size in 1..max_size {
                // Take a window of that square, this gives us the bounds quickly without copying the arrays
                let window = get_sub_grid(&forrest, coord, line_num, size+1);

                // Check each corner, falling out when one corner isn't a tree
                let tr = window[size][0];
                if tr != '#' {
                    continue;
                }

                let bl = window[0][size];
                if bl != '#' { 
                    continue;
                }

                let br = window[size][size];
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

// Creates a window covering the grid without coying the grid
// This allows us to check its outer bounds without caring what is in the middle
fn get_sub_grid<'grid, const ROWS: usize, const COLS: usize> (
    grid: &'grid [[char; COLS]; ROWS], 
    x: usize, 
    y: usize, 
    size: usize) -> Vec<&'grid [char]> {
        dbg!(size);
        dbg!(x);
        dbg!(y);
        grid[y..y + size]
            .iter()
            .map(|row| &row[x..x + size])
            .collect()
    }

fn read_lines(buffer: io::BufReader<fs::File>) -> io::Lines<io::BufReader<fs::File>> {
    return buffer.lines();
}

fn open_file(path: impl AsRef<path::Path>) -> io::Result<io::BufReader<fs::File>> {
    let file = fs::File::open(path)?;
    return Ok(io::BufReader::new(file));
}

