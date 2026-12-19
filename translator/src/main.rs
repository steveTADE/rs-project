use std::{env,
    process::ExitCode,
    thread,
    time::Duration};
use arboard::Clipboard;
const ASCII_WORD_ARR : [char; 100] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
'!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/', ':', ';', '<', '=', '>', '?', '@', '[', '\\', ']',
'^', '_', '`', '{', '|', '}', '~', ' ', '\t', '\n', '\r', '\x0b', '\x0c'];
const ARROW_INSTRUCTIONS : [char; 3] = ['|', '<', '>'];
const ERROR_MSG : &str = "\x1b[1;31merror\x1b[0m : ";
const HELP_MSG : &str ="
this is a translator, i haven't given this a name yet but its very simple
enter eng, output arrow instructions
enter arrow instructions, output eng
only english and arrows (everything else it will reject)
the translator will automatically pick whether to construct to arrow or destruct to eng
";
//TODO make this able to read files and output a translated file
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
    let tmp : String = translate_words.iter().collect();
    if tmp == "-h" || tmp == "--help"{
        println!("{}", HELP_MSG);
        return ExitCode::SUCCESS
    }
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
    thread::sleep(Duration::from_micros(1)); // give clipboard managers time to read it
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
fn destruct_to_eng(translate_this : Vec<char>) -> String{ //somehow this is simpler than construct to arrow
    let mut pointer: usize             = 0;
    let mut constructed_string: String = String::new();
    let mut left :usize                = 0;
    let mut right:usize                = 100;

    for chr in translate_this{
        if left > right { // this should NEVER happen unless the user did something RLLY crazy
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
    let mut left:usize;
    let mut right:usize;
    let mut constructed_string: String = String::new();
    let mut pointer_index: usize       = 0;
    //println!("{:?}", translate_this);
    for chr in translate_this{
        left  = 0;
        right = 100;
        //println!("{}, {}, {}",chr, pointer_index, constructed_string);
        while left < right{
            let target_index = ASCII_WORD_ARR.iter().position(|&ch| ch == chr).unwrap();
            //print!(" {}", pointer_index);
            if pointer_index == target_index{
                constructed_string.push(ARROW_INSTRUCTIONS[0]);
                break;
            }
            else if pointer_index > target_index{
                constructed_string.push(ARROW_INSTRUCTIONS[1]);
                right = pointer_index;
            }
            else{
                constructed_string.push(ARROW_INSTRUCTIONS[2]);
                left = pointer_index;
            }
            pointer_index = left + (right - left) / 2;
        }
    }
    return constructed_string; 
}