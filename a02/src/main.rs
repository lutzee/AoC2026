use std::fs;
use std::collections::HashMap;

fn main() {
    let file = read_file();

    // For part 2, we collect the instructions and group them by count of how many each have
    // As expected there was a pesky 0 count, no g instructions in my input
    let instructions: HashMap<char, usize> = collect_instructions(file.clone());

    // Again for part 2, a new order for the instructions, r must be first, then its the reverse of the repeated pattern that's left
    // This creates the descending distance for the instructions
    let remap_order: Vec<char> = "rvbgyo".chars().collect();

    let mut new_instruction_order: String = String::new();

    // Now we generate the new instruction string for part 2 so the part 1 code can use it
    for character in remap_order {
        if instructions.contains_key(&character) {
            new_instruction_order.push_str(&generate_chars(character, instructions[&character]));
        }
    }

    // Convert the string into the instruction order vector
    let longest_distance_instructions: Vec<char> = new_instruction_order.chars().collect();

    // part 1
    execute_instructions(file);

    // part 2
    execute_instructions(longest_distance_instructions);
}

fn execute_instructions(instructions: Vec<char>) {
    // define the pattern for the route, the pattern is twice so we can slice it later without having to deal with a circular list
    let pattern = "roygbvroygbv";

    // pos is the current type on the current place the robot is, so we start at r
    let mut pos = 'r';

    // result trackign
    let mut result = 0;

    for step in instructions {
        if let Some(start_index) = pattern.find(pos) {
            // we have the current position
            // step is the target position, diff the positions in the pattern to get the distance
            // travelled
            // First remove the leading characters we don't need
            let sub = &pattern[start_index..];

            if step == pos {
                result += 6
            } else if let Some(index) = sub.find(step) {
                result += index;
                pos = step;
            }
        }
    }

    println!("{}", result);
}

fn generate_chars(character: char, times: usize) -> String {
    return std::iter::repeat_n(character, times).collect();
}

fn collect_instructions(file: Vec<char>) -> HashMap<char, usize> {
    return file.into_iter().fold(HashMap::new(), 
        |mut acc, x| { 
            *acc.entry(x).or_insert(0) += 1;
            acc
       });
}

fn read_file() -> Vec<char> {
    let file = fs::read_to_string("./input").expect("the input file to be there");

    return file.chars().collect();
}
