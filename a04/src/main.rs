use std::io;
use std::fs;
use std::io::BufRead;
use std::path;
use std::time::Instant;

// a04 assumptions
// 1. The absolute minimum that a line _could_ be before parsing is the distinct number of colours
// 2. The absolute maximum is input with trailing ? trimmed, they don't matter here

fn main() {
    let mut start = Instant::now();

    // Part 1
    let file = open_file("./input").expect("The input file to open");

    let mut final_total = 0;
    // process one at a time
    for line in read_lines(file).map_while(Result::ok) {
        let result = process(&line);

        // and sum the results
        final_total += result;
    }

    println!("{final_total}");

    let mut elapsed = start.elapsed();
    println!("took {:?}", elapsed);

    // Part 2
    start = Instant::now();

    let mut input = fs::read_to_string("./input").expect("the input file to be read");

    input.retain(|c| c != '\n');
    let result = process(&input);

    println!("{result}");

    elapsed = start.elapsed();
    println!("took {:?}", elapsed);
}

fn process(line: &str) -> usize {
    let trimmed_line = line.trim_end_matches('?');
    let cap = trimmed_line.len();
    // If the trimmed line is 0, all characters were ? so the smallest instruction count is 1, no need to check it
    if cap == 0 {
        return 1;
    }

    // Get the remaining input as chars
    let chars: Vec<_> = trimmed_line.chars().collect();

    // Also then get the distinct visible instructions
    let mut distinct_chars = chars.clone();
    distinct_chars.sort_unstable();
    distinct_chars.dedup();
    distinct_chars.retain(|&c| c != '?');

    // and find how many there are
    let distinct_chars = distinct_chars.len();

    // If we only have 1 visible instruction, we know the smallest is 1
    if distinct_chars == 1 {
        return 1;
    }

    // Then we start with the smallest possible value for the number of instructions, up to the cap size based on the entire input without trailing ?
    'k: for k in distinct_chars..=cap {
        // We need to check that a character repeated can never clash with a known
        // character from earlier in the sequence
        // If we char_index MOD possible max length then we can store this char at the slot in the patten, which is the slots vec
        let mut slots: Vec<Option<char>> = vec![None; k];
        for (index, c) in chars.iter().enumerate() {     
            // char index % k gets us the slot in the patten
            // For the first pass in k then the slot will be empty
            let slot_index = index % k;

            // We don't need to store ?, as it tells us nothing useful
            if c == &'?' {
                continue;
            }

            // If a slot has no current value, then store the current character
            // But if the slot has a character that is different, this is an incorrect solve
            // We continue the k loop, bypassing breaking out of the inner loop entirely
            match slots[slot_index] {
                None => { 
                    slots[slot_index] = Some(*c); 
                },
                Some(slot) => {
                    if slot != *c {
                        continue 'k;
                    } 
                }
            }
        }

        // If we get here, then the inner loop completed to the end for a value of k, we can safely return this as the samllest k value which is the smallest patten length
        return k;
    }

    return 1;
}

fn read_lines(buffer: io::BufReader<fs::File>) -> io::Lines<io::BufReader<fs::File>> {
    return buffer.lines();
}

fn open_file(path: impl AsRef<path::Path>) -> io::Result<io::BufReader<fs::File>> {
    let file = fs::File::open(path)?;
    return Ok(io::BufReader::new(file));
}
