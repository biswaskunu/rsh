use core::panic;
use std::env;
use std::io::{Write, stdin, stdout};
use std::path::Path;
use std::process::Command;

fn main(){
    // use the `>` character as the prompt
    // need to explicitly flush this to ensure it prints before read_line
    loop{
        print!("rsh-> ");
        if let Err(e) = stdout().flush() {
            panic!("{}",e);
        }

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        // everything after the first whitespace character is interpreted as args to the command
        let mut parts = input.trim().split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;


        match command {
            "cd" => {
                // default to '/' as new directory if one was not provided
                let new_dir = args.peekable().peek().map_or("/", |x: &&str| *x);

                let root = Path::new(new_dir);
                if let Err(e) = env::set_current_dir(&root) {
                    eprintln!("{}", e);
                }
            },
            
            "exit" => return,

            command => {
                let child = Command::new(command)
                    .args(args)
                    .spawn();

                let _ = match child{
                    Ok(mut c) => c.wait(),
                    Err(e) => panic!("{}",e)
                };
            }
        }
    }
}