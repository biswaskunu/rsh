use std::io::{Write, stdin, stdout};
use std::process::Command;

fn main(){
    // use the `>` character as the prompt
    // need to explicitly flush this to ensure it prints before read_line
    loop{
        print!("rsh-> ");
        let _ = stdout().flush();

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        // everything after the first whitespace character is interpreted as args to the command
        let mut parts = input.trim().split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;


        let mut child = Command::new(command)
            .args(args)
            .spawn()
            .unwrap();

        let _ = child.wait();
    }
}