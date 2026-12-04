use std::env;
use std::io::{ErrorKind, Write, stdin, stdout};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};

fn main(){
    loop{
        print!("rsh-> ");
        if let Err(e) = stdout().flush() {
            eprintln!("{e}");
            break;
        }

        let mut input = String::new();
        match stdin().read_line(&mut input){
            Ok(0) => break,
            Ok(_) => {
                if input.trim().is_empty() {
                    continue;
                }
            },
            Err(e) => {
                eprintln!("rsh: failed to read input: {e}");
                continue;
            }
        }

        let commands = match parse_pipeline(&input) {
            Ok(commands) => commands,
            Err(e) => {
                eprintln!("rsh: {e}");
                continue;
            }
        };

        // must be peekable so we know when we are on the last command
        let mut full_commands = commands.into_iter().peekable();
        let mut previous_stdout: Option<ChildStdout> = None;
        let mut children: Vec<Child> = Vec::new();

        while let Some(command_line) = full_commands.next()  {

            // everything after the first whitespace character is interpreted as args to the command
            let mut parts = command_line.into_iter();
            let command = match parts.next(){
                Some(s) => s,
                None => continue
            };
            let args = parts;


            match command {
                "cd" => {
                    // default to '/home/' as new directory if one was not provided
                    let home_dir = env::var("HOME");

                    let new_dir = match args.peekable().peek() {
                        Some(path) => *path,
                        None => match home_dir {
                            Ok(ref path) => path.as_str(),
                            Err(e) => {
                                eprintln!("rsh: cd: HOME not set: {e}");
                                continue;
                            }
                        },
                    };

                    let root = Path::new(&new_dir);
                    if let Err(e) = env::set_current_dir(&root) {
                        eprintln!("{}", e);
                    }
                },
                "pwd" => {
                    let current_dir = env::current_dir();
                    match current_dir {
                        Ok(path) => println!("{}", path.display()),
                        Err(e) => eprintln!("rsh: pwd error:  {e}")
                    }
                }
                
                "exit" => return,

                command => {
                    let stdin = match previous_stdout.take() {
                        Some(output) => Stdio::from(output),
                        None => Stdio::inherit(),
                    };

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
                            if full_commands.peek().is_some() {
                                previous_stdout = c.stdout.take();
                            }
                            children.push(c);
                        },
                        Err(error) => match error
                            .kind() {
                                ErrorKind::NotFound => {
                                    eprintln!("rsh: command not found: {command}");
                                    break;
                                }
                                other_error => {
                                    eprintln!("rsh: failed to execute {command}: {other_error}");
                                }
                            },
                    };
                }
            }
        }

        // waiting for every child to avoid deadlock
        for mut child in children {
            if let Err(e) = child.wait() {
                eprintln!("rsh: failed to wait for child: {}", e);
            }
        }

    }
}

fn parse_pipeline(input: &str) -> Result<Vec<Vec<&str>>, String> {
    input.trim()
        .split('|')
        .map(|command| {

            let parts: Vec<&str> = command.split_whitespace().collect();
            if parts.is_empty() {
                return Err("Empty command in pipeline".to_string());
            }

            Ok(parts)

        })
        .collect::<Result<Vec<_>, String>>()
}