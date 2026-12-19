use std::{env, fs, path::{Path, PathBuf}, process::ExitCode, thread, time::Duration};
use arboard::Clipboard;
const ASCII_WORD_ARR : [char; 100] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
'!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/', ':', ';', '<', '=', '>', '?', '@', '[', '\\', ']',
'^', '_', '`', '{', '|', '}', '~', ' ', '\t', '\n', '\r', '\x0b', '\x0c'];
const ARROW_INSTRUCTIONS : [char; 3] = ['|', '<', '>'];
const ERROR_MSG : &str = "\x1b[1;31merror\x1b[0m : ";
const HELP_MSG : &str ="
simple nameless translator
    - enter file dir, output translated file
    - enter eng, output arrow instructions 
    - enter arrow instructions, output eng
    - this process is automatic, just input and you get output
\x1b[0;33mwarning\x1b[0m:
    - translate arrow instructions at any point other than the start it will output gibberish
    - only english or arrows
    will \x1b[1;31mfail\x1b[0m at:
        - non-utf8 char
        - non-eng (中文, 漢字, etc you get the idea)
        - broken arrow instructions (you get gibberish)
";
enum InputKind {
    Arrows,
    English,
    Invalid,
}
fn translated_path(input: &Path) -> PathBuf {
    let stem = input.file_stem().unwrap().to_string_lossy();
    input.with_file_name(match input.extension() {
        Some(ext) => format!("{stem}_translated.{}", ext.to_string_lossy()),
        None      => format!("{stem}_translated"),
    })
}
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
    let args: Vec<String> = match env::args_os()
    .skip(1)// this skips the command itself
    .map(|arg| arg.into_string())
    .collect::<Result<Vec<_>, _>>(){
        Ok(args) => args,
        Err(_) => {
            println!("{}non-UTF-8 characters", ERROR_MSG);
            return ExitCode::FAILURE
        }
    };
    let input = args.join(" ");
    if input.is_empty() {
        println!("{}null input", ERROR_MSG);
        return ExitCode::FAILURE
    }
    else if input == "-h" || input == "--help" {
        println!("{}", HELP_MSG);
        return ExitCode::SUCCESS
    }

    let (translation_input, output_path) = if Path::new(&input).is_file() {
        let output_path = translated_path(Path::new(&input));
        let contents = match fs::read_to_string(&input) {
            Ok(contents) => contents,
            Err(error) => {
                println!("{}could not read input file: {}", ERROR_MSG, error);
                return ExitCode::FAILURE
            }
        };
        (contents, Some(output_path))
    } else {
        (input, None)
    };

    let translation_words: Vec<char> = translation_input.chars().collect();
    let actual_output = match classify(&translation_input) {
        InputKind::Arrows => destruct_to_eng(translation_words),
        InputKind::English => construct_to_arrow(translation_words),
        InputKind::Invalid => {
            println!("{}not eng (im american, ts gibberish to me)", ERROR_MSG);
            return ExitCode::FAILURE
        }
    };
    let mut clippy = Clipboard::new().unwrap();
    let output : String;
    if let Some(output_path) = output_path {
        if let Err(error) = fs::write(&output_path, actual_output) {
            println!("{}could not write output file: {error}", ERROR_MSG);
            return ExitCode::FAILURE
        }
        output = String::from(output_path.to_string_lossy());
        println!("translated file saved to {}", output_path.display());
    }
    else {
        // this only happens if it didn't fail or user didn't enter file
        output = format!("\"{}\"", actual_output); // output
        println!("check clipboard , if not there use this \"{}\"", actual_output);
    }
    clippy.set_text(output).unwrap();
    thread::sleep(Duration::from_millis(1)); // give clipboard managers time to read it
    ExitCode::SUCCESS
}

fn classify(input: &str) -> InputKind {
    if input.chars().all(|ch| ARROW_INSTRUCTIONS.contains(&ch)) {
        InputKind::Arrows
    } else if input.chars().all(|ch| ASCII_WORD_ARR.contains(&ch)) {
        InputKind::English
    } else {
        InputKind::Invalid
    }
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
        //this will never be triggered so just ignore it
        //if left > right { // this should NEVER happen unless the user did something RLLY crazy
        //    return '�'.to_string()
        //}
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
