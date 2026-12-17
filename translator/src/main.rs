use core::ascii;
use std::process::exit;
use std::ptr::null;
use std::{env, process::ExitCode};
use arboard::Clipboard;
use std::thread;
use std::time::Duration;
const ASCII_WORD_ARR : [char; 100] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
'!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/', ':', ';', '<', '=', '>', '?', '@', '[', '\\', ']',
'^', '_', '`', '{', '|', '}', '~', ' ', '\t', '\n', '\r', '\x0b', '\x0c'];

const ARROW_INSTRUCTIONS : [char; 3] = ['|', '<', '>'];

const ERROR_MSG : &str = "\x1b[1;31merror\x1b[0m : ";
/*
receives arg, return output as clipboard or paste it to terminal
instructions
    - get input
        checks what it is (done)
            if too long / null / not english
                return error to user then exitcode
            if arrows
                destruct to eng
            if english
                construct to arrows
    - get output from functions
    - construct the output to a single string
    - somehow put string into the clipboard universally
        - works
            - report to user its alrdy in their clipboard and exit program
        - if fail
            - report then paste it into the terminal
*/
fn main () -> ExitCode{
    let translate_words : Vec<char> = env::args()
    .skip(1)// this skips the command itself
    .collect::<Vec<String>>()
    .join(" ")
    .chars()
    .collect();
    let actual_output : String;
    let mut clippy = Clipboard::new().unwrap();
    if translate_words == []{ // check for null
        println!("{}null input", ERROR_MSG);
        return ExitCode::FAILURE
    }
    else if translate_words.iter().all(|w| ARROW_INSTRUCTIONS.contains(&w)){ // checks for ONLY arrows instructions
        //translate to english
        actual_output = destruct_to_eng(translate_words);
        if actual_output == ' '.to_string(){
            println!("{} translator failed", ERROR_MSG);
            return ExitCode::FAILURE
        }
    }
    else if translate_words.iter().all(|w| ASCII_WORD_ARR.contains(&w)){
        //translate to arrows
        actual_output = construct_to_arrow(translate_words);
    }
    else {// if gibbrish
        println!("{}not eng (im american, ts gibbrish to me)", ERROR_MSG);
        return ExitCode::FAILURE
    }
    // this can only happen if input not (not eng or null)
    clippy.set_text(format!("\"{}\"", actual_output)).unwrap(); // output
    thread::sleep(Duration::from_millis(1)); // give clipboard managers time to read it
    println!("check clipboard , if not there use this \"{}\"", actual_output);
    ExitCode::SUCCESS
}

/*
input arrows, output english
instructions
    - read input
    - split it with every | it has to every individual strings
    - reverse binary search with string instruction
        works
            put it into an output array
        fails
            return immediately with error
*/
fn destruct_to_eng(translate_this : Vec<char>) -> String{
    let mut pointer: usize             = 0;
    let mut constructed_string: String = String::new();
    let mut left :usize                = 0;
    let mut right:usize                = 100;

    for chr in translate_this{
        if left > right { // this should NOT happen unless the user enter something wrong
            return ' '.to_string()
        }
        if chr == ARROW_INSTRUCTIONS[0]{// reset + mark this down
            constructed_string.push(ASCII_WORD_ARR[pointer]);
            left  = 0;
            right = 100;
            continue;
        }
        else if chr == ARROW_INSTRUCTIONS[1]{
            right = pointer;
        }
        else {
            left = pointer;
        }
        pointer = left + (right - left) / 2;
    }
    return constructed_string;
}

/*
input english, output arrows
instructions
    - read input
    - use binary saerch, get string
    - construct arrow strings to an output
    - return output
*/
fn construct_to_arrow(translate_this : Vec<char>) -> String {
    let mut pointer: usize = 0;
    let mut constructed_string: String = String::new();
    //println!("{:?}", translate_this);
    for chr in translate_this{
        pointer = binary_search(pointer, chr, &mut constructed_string);
        //println!("{}, {}, {}",chr, pointer, constructed_string);
    }
    return constructed_string;

}

fn binary_search (last_index : usize, target : char, buffer : &mut String) -> usize{
    let mut left:usize  = 0;
    let mut right:usize = 100;
    let mut pointer_index: usize = last_index;
    let target_index = ASCII_WORD_ARR.iter().position(|&ch| ch == target).unwrap();
    //print!("{}",target_index);
    while left < right{
        //print!(" {}", pointer_index);
        if pointer_index == target_index{
            buffer.push(ARROW_INSTRUCTIONS[0]);
            break;
        }
        else if pointer_index > target_index{
            buffer.push(ARROW_INSTRUCTIONS[1]);
            right = pointer_index;
        }
        else{
            buffer.push(ARROW_INSTRUCTIONS[2]);
            left = pointer_index;
        }
        pointer_index = left + (right - left) / 2;
    }
    return pointer_index
}
