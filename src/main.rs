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

        // trim removes the newline escape seq caused by the enter key
        let command = input.trim(); 

        let mut child = Command::new(command)
            .spawn()
            .unwrap();

        let _ = child.wait();
    }
}