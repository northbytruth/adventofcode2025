use std::fs::File;
use std::io::prelude::*;
use std::path::Path;
use std::fmt;

const DIAL_START: i16 = 50;

enum DialDirection {
    Left,
    Right
}

impl fmt::Display for DialDirection {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            DialDirection::Left => write!(f, "Left"),
            DialDirection::Right => write!(f, "Right"),
        }
    }
}

struct Instruction {
    direction: DialDirection,
    count: i16,
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Direction:{} Count:{}", self.direction, self.count)
    }
}

fn main() {

    println!("* * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * *");
    println!(" * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * ");
    println!("* * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * *");
    println!("               --- Day 1: Secret Entrance ---");
    println!("* * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * *");
    println!(" * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * ");
    println!("* * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * *");

    // Create a path to the desired file
    let path = Path::new("/Users/aran/Code/adventofcode2025/day_1/input_test_ans_3.dat");
    let display = path.display();
    

    // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = match File::open(&path) {
        Err(why) => panic!("couldn't open {}: {}", display, why),
        Ok(file) => file,
    };

    // Read the file contents into a string, returns `io::Result<usize>`
    let mut s = String::new();
    match file.read_to_string(&mut s) {
        Err(why) => panic!("couldn't read {}: {}", display, why),
        Ok(_) => println!("File Loaded"),
    }

    // `file` goes out of scope, and the "hello.txt" file gets closed

    // convert s into string array by splitting
    let code_instructions = s.split('\n');

    let mut dial_position = DIAL_START;
    let mut count_zeroes = 0;

    for instruction in code_instructions {
        println!("Dial position: {}", dial_position);
        let inst = parse_instruction(instruction);
        println!("Move: {}", inst);

        let extra_zero = extract_zero_counts(&inst, dial_position);
        count_zeroes = count_zeroes + extra_zero;
        
        dial_position = apply_instruction(&inst, dial_position);
        // if dial_position == 0 {
        //     count_zeroes = count_zeroes + 1;
        // }
        println!("Count of Zero Clicked: {}",count_zeroes)
    }
}

fn extract_zero_counts(instruction: &Instruction, dial_position: i16) -> i16 {
    // Full loop cross over
    let full_cycles = instruction.count / 100;

    // Partial loop cross over
    let adjusted_count = instruction.count - full_cycles*100;
    
    match instruction.direction {
        DialDirection::Left => {
            if (dial_position - adjusted_count) < 0 {
                return full_cycles + 1;
            }
        },
        DialDirection::Right => {
            if (dial_position + adjusted_count) > 99 {
                return full_cycles + 1;
            }
        }
    }
    
    return full_cycles;
}

fn parse_instruction(raw_instruction: &str) -> Instruction {
    // check character prefix
    let (str_direction,str_count)  = raw_instruction.split_at(1);
    
    // convert rest to number
    let parsed_count = match str_count.parse::<i16>(){
        Ok(x) => x,
        Err(_) => panic!("Parse failure")
    };

    let parsed_direction = match str_direction {
        "L" => DialDirection::Left,
        "R" => DialDirection::Right,
        &_ => panic!("Invalid enum")
    };

    return Instruction{
        direction: parsed_direction,
        count: parsed_count
    };
}

fn apply_instruction(instruction: &Instruction, current_position: i16) -> i16 {

    let adjusted_count = instruction.count - ((instruction.count / 100)*100);

    let position_after_move = match instruction.direction {
        DialDirection::Left => current_position - adjusted_count,
        DialDirection::Right => current_position + adjusted_count,
    };

    if position_after_move > 99 {
        return position_after_move - 100;
    }

    if position_after_move < 0 {
        return position_after_move + 100;
    }

    return position_after_move;
}
