use core::panic;
use std::env;
use std::io::{Write, stdin, stdout};
use std::path::Path;
use std::process::{Child, Command, Stdio};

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

        // must be peekable so we know when we are on the last command
        let mut full_commands = input.trim().split(" | ").peekable();
        let mut previous_command = None;

        while let Some(command_line) = full_commands.next()  {

            // everything after the first whitespace character is interpreted as args to the command
            let mut parts = command_line.trim().split_whitespace();
            let command = parts.next().unwrap();  //erroor to be handeled
            let args = parts;


            match command {
                "cd" => {
                    // default to '/' as new directory if one was not provided
                    let new_dir = args.peekable().peek().map_or("/", |x: &&str | *x);

                    let root = Path::new(new_dir);
                    if let Err(e) = env::set_current_dir(&root) {
                        eprintln!("{}", e);
                    }
                },
                
                "exit" => return,

                command => {
                    let stdin = previous_command
                        .map_or(
                            Stdio::inherit(), |output: Child| Stdio::from(output.stdout.unwrap()));

                    let stdout = if full_commands.peek().is_some() {
                        // there is another command piped behind this one ,prepare to send output to the next command
                        Stdio::piped()
                    } else {
                        // there are no more commands piped behind this one send output to shell stdout
                        Stdio::inherit()
                    };

                    let output = Command::new(command)
                        .args(args)
                        .stdin(stdin)
                        .stdout(stdout)
                        .spawn();

                    match output {
                        Ok(mut c) => { 
                            let _ = c.wait();
                            previous_command = Some(c);
                        },
                        Err(e) => {
                            previous_command = None;
                            eprintln!("{}", e);
                        },
                    };
                }
            }
        }

    }
}