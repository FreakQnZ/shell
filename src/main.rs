mod parser;
mod exec;
mod helper;

use std::{env, io};
use std::io::Write;

fn main() {
    loop {
        // REPL loop thingy
        print!("{} % ", env::current_dir().expect("Error Showing Current Directory").display());
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let result = parser::parse(input);

        let args = match result {
            Ok(tokens) => tokens,
            Err(e) => {
                println!("Error parsing command: {}", e);
                continue;
            }
        };

        match args[0].as_str() {
            "exit" => {
                break;
            }
            "cd" => {
                helper::change_directory(&args)
            }
            command => {
                let cmd = helper::find_cmd_in_path(command);
                match cmd {
                    Some(path) => {
                        // println!("Dir is {}", path.display());
                        exec::run_cmd(&path.to_str().expect("Error Converting PathBuf to Str"), &args[1..])
                    }
                    None => {
                        println!("Command not found: {}", input);
                    }
                }
            }
        }

    }
}
