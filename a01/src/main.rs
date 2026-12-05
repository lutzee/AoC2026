use std::fs;
use std::io;
use std::path;
use std::io::BufRead;
use std::collections::HashMap;
use std::cmp::Reverse;

fn main()  {
    let mut lost_item_types: HashMap<i32, i32> = HashMap::new();
    let file = open_file("./input").expect("The input file to be opened");

    // read the file into lines
    for line in read_lines(file).map_while(Result::ok) {
        if line.trim().is_empty() {
            continue;
        }

        // parse each line as an int, we will need to multiply them later
        let line_id = line.parse().expect("the int to be parsed dammit");

        // Count the item type ids as we add them to the dictionary, saves a first pass reading all the lines into memory first
        *lost_item_types.entry(line_id).or_insert(0) += 1;
    }

    // Convert to a vector now so we can sort
    let mut sorted: Vec<_> = lost_item_types.iter().collect();

    // Descending sort the counts then take the top 3 ids and multiply them
    sorted.sort_by_key(|&(_, val)| Reverse(val));
    let q1_result: i32 = sorted[0..=2].iter().map(|kv| kv.0).product();

    println!("{}", q1_result);

    // Now take the last 3 elements for q2 to get the lowest ids and multiply them
    let q2_result: i32 = sorted[sorted.len() - 3..].iter().map(|kv| kv.0).product();

    println!("{}", q2_result);
}

fn read_lines(buffer: io::BufReader<fs::File>) -> io::Lines<io::BufReader<fs::File>> {
    return buffer.lines();
}

fn open_file(path: impl AsRef<path::Path>) -> io::Result<io::BufReader<fs::File>> {
    let file = fs::File::open(path)?;
    return Ok(io::BufReader::new(file));
}

