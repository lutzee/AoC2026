// microwave input
// initial value: 0
//
// Buttons are my input file
// [A] - String Appends the digit to the display _unless_ display is just 0
// [*A] - Numerically Multiplies the displayed input by A. Applies to numeric 0, so 0*A is still 0
// [/A] - Numerically Divides the display by A, ROUNDED DOWN
// [A -> B] - String replaces all A with B
// [oct] - Replaces the screen's input with the octal version of its numerical value
// [bksp] - Removes the right-most digit of the displayed value, if only 1 digit then value becomes 0

// Aim - find every number that they can reach with 3 presses

// Thoughts
// We need all combinations of the inputs up to collections of 3
// We then need to process them with the inputs starting at 0

// Q. Do any combinations ever end up as 0 always? - if so these can be skipped
// i.e.
// 1. all inputs in a set are multiply
// 2. all instructions are divide
// 3. all instructions are oct
// 4. all instructions are bksp
//
// The same logic can be applied to skip the above instructions when they are they otherwise would still produce a 0
// As we need only the _distinct_ outputs

use regex::Regex;
use std::fs;
use std::time::Instant;
use std::collections::HashSet;
use std::fmt;

const DEBUG: bool = false;

#[derive(Clone)]
enum Op {
    Append(usize),       // [A]
    Multiply(usize),     // [*A]
    Divide(usize),       // [/A]
    Swap { from: usize, to: usize }, // [A->B]
    Oct,               // [oct]
    Backspace,         // [bksp]
}

impl fmt::Display for Op {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Op::Append(a) => write!(formatter, "[{a}]"),
            Op::Multiply(m) => write!(formatter, "[*{m}]"),
            Op::Divide(d) => write!(formatter, "[/{d}]"),
            Op::Swap { from, to } => write!(formatter, "[{from}->{to}]"),
            Op::Backspace => write!(formatter, "[bksp]"),
            Op::Oct => write!(formatter, "[oct]"),
        }
    }
}

impl Op {
    fn keeps_zero(&self) -> bool {
        match self {
            Op::Append(a) => *a == 0,
            Op::Multiply(_) => true,
            Op::Divide(_) => true,
            // Only retains 0 when from isn't 0 or both to and from is 0
            Op::Swap { from, to } =>  (*from == 0 && *to == 0) || *from != 0,
            Op::Backspace => true,
            Op::Oct => true
        }
    }

    fn calculate(&self, display: usize) -> usize {
        match self {
            Op::Append(a) => {
                let mut working_a = *a;
                // When a is 0, then we just multiply by 10
                if working_a == 0 {
                    return display * 10;
                }

                if display == 0 {
                    return *a;
                }

                // Otherwise, divide a by 10 and multiply the display by 10 until a is 0
                let mut working_display = display;

                while working_a > 0 {
                    working_a /= 10;
                    working_display = working_display * 10;
                }

                return working_display + *a;
            },
            Op::Multiply(m) => display * m,
            Op::Divide(d) => {
                if *d == 0 {
                    return display; // no-op
                }

                return display / *d;
            },
            Op::Swap { from, to } => {
                let mut display_str = display.to_string();
                display_str = display_str.replace(&from.to_string(), &to.to_string());
                return display_str.parse().unwrap();
            },
            Op::Backspace => {
                // tends to 0, and single digit /10 becomes 0
                return display / 10;
            },
            Op::Oct => {
                if display == 0 {
                    return display;
                }
                let mut working_display = display;
                let mut octal = 0;
                let mut place = 1;
                while working_display > 0 {
                    let remainder = working_display % 8;
                    octal += remainder * place;
                    place *= 10;
                    working_display /= 8;
                }

                return octal;
            }
        }
    }
}

fn main() {
    let start = Instant::now();
    let input = fs::read_to_string("./input").expect("the input file to be read");

    let instructions = parse_inputs(&input);

    // for instruction in instructions {
    //     instruction.print();
    // }

    // Part 1
    let max_instructions = 3;

    let mut instruction_set = Vec::<&Op>::new();
    let mut valid_instructon_sets = HashSet::<usize>::new();
    let display: usize = 0;

    explore(&mut instruction_set, display, &instructions, max_instructions, &mut valid_instructon_sets);

    let final_result = valid_instructon_sets.iter().sum::<usize>();

    println!("{final_result}");

    let elapsed = start.elapsed();
    println!("took {:?}", elapsed);

    // part 2
    explore_part2(&instructions);
}

fn explore_part2(instructions: &[Op]) {

    let start = Instant::now();
    let mut valid_instructon_sets = HashSet::<usize>::new();
    let mut displays_to_check = Vec::<usize>::new();
    displays_to_check.push(0);

    while displays_to_check.len() != 0 {
        let display = displays_to_check.pop();
        for instruction in instructions {
            let value = instruction.calculate(display.expect("the display to be available"));

            if value <= 9999 {
                if valid_instructon_sets.insert(value) {
                    displays_to_check.push(value);
                }
            }
        }
    }

    println!("{}", valid_instructon_sets.iter().sum::<usize>());

    let elapsed = start.elapsed();
    println!("took {:?}", elapsed);
}

fn explore<'op>(prefix: &mut Vec<&'op Op>, display: usize, instructions: &'op [Op], max_len: usize, valid_instructon_sets: &mut HashSet::<usize>) {
    // this prefix is a valid sequence, so handle it here

    if DEBUG {
        print_set(prefix);
    }

    // Set is valid at this depth
    if prefix.len() > 0 {
        valid_instructon_sets.insert(display);
    }

    if prefix.len() == max_len {
        return; // we've reached the depth limit, go back up
    }

    for c in instructions {
        // Don't bother starting here, as this is the same as a shorter sequence
        if prefix.len() == 0 && c.keeps_zero() {
            continue;
        }

        let next = c.calculate(display);

        // If the instruction does nothing or the instruction returns us to 0, then this set is
        // represented by a smaller set that already starts there
        if next == display || next == 0 {
            continue;
        }

        prefix.push(c);      // go one level deeper
        explore(prefix, next, instructions, max_len, valid_instructon_sets);
        prefix.pop();        // come back up and try the next option
    }
}

fn print_set<'op>(prefix: &mut Vec<&'op Op>) {
    for item in prefix {
        print!("{item}");
    }
    println!();
}

fn parse_inputs(inputs: &str) -> Vec<Op> {
    let regex = Regex::new(r"(?<basic>\[(?<basicnum>[0-9]+)\])|(?<divide>\[/(?<dividenum>[0-9]+)\])|(?<multiply>\[\*(?<multiplynum>[0-9]+)\])|(?<oct>\[oct\])|(?<bksp>\[bksp\])|(?<swap>\[(?<numstart>[0-9]+)->(?<numend>[0-9]+)\])")
        .expect("the regex to be valid");

    let mut instructions = Vec::<Op>::new();

    // captures_iter finds every match in the text
    for caps in regex.captures_iter(inputs) {
        // caps.name("...") looks up a named group; it's an Option
        if let Some(_) = caps.name("basic") {
            if let Some(num) = caps.name("basicnum") {
                let value: usize = num.as_str().parse().unwrap();
                instructions.push(Op::Append(value));
            }
        }

        if let Some(_) = caps.name("divide") {
            if let Some(divide_num) = caps.name("dividenum") {
                let value: usize = divide_num.as_str().parse().unwrap();

                instructions.push(Op::Divide(value));
            }
        }


        if let Some(_) = caps.name("multiply") {
            if let Some(multiply_num) = caps.name("multiplynum") {
                let value: usize = multiply_num.as_str().parse().unwrap();
                instructions.push(Op::Multiply(value));
            }
        }

        if let Some(_) = caps.name("swap") {
            if let Some(num_start) = caps.name("numstart") {
                let value_start: usize = num_start.as_str().parse().unwrap();

                if let Some(num_end) = caps.name("numend") {
                    let value_end: usize = num_end.as_str().parse().unwrap();

                    instructions.push(Op::Swap { from: value_start, to: value_end });
                }
            }
        }

        if let Some(_) = caps.name("oct") {
            instructions.push(Op::Oct);
        }

        if let Some(_) = caps.name("bksp") {
            instructions.push(Op::Backspace);
        }

    }

    return instructions;
}
