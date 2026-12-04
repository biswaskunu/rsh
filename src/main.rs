use std::{io::stdin, process::Command};

fn main(){

    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();

    // trim removes the newline escape seq caused by the enter key
    let command = input.trim(); 

    Command::new(command)
        .spawn()
        .unwrap();
}