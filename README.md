# rsh

**rsh** is a minimal Unix-like command-line shell written in Rust. It is a learning project focused on understanding command execution, process management, pipelines, and fundamental operating system concepts.

## Features

- Interactive command prompt
- External command execution with arguments
- Built-in commands:
  - `cd` — change the current working directory
  - `pwd` — print the current working directory
  - `exit` — exit the shell
- Command pipelines using `|`
- Concurrent execution of pipeline processes
- Basic pipeline validation and error handling
- Graceful handling of empty input and EOF
- Integration tests for core functionality

## Getting Started

### Prerequisites

- Rust toolchain (Cargo)
- A Unix-like environment
- Common command-line utilities such as `ls`, `grep`, `wc`, and `seq` for trying examples

### Clone the repository

```bash
git clone https://github.com/biswaskunu/rsh.git
cd rsh
```

### Build

```bash
cargo build --release
```

### Run

```bash
cargo run
```

You should see the shell prompt:

```text
rsh->
```

## Usage

Run commands just as you would in a basic command-line shell:

```bash
rsh-> pwd
rsh-> ls
rsh-> echo Hello, World!
```

Change directories:

```bash
rsh-> cd /tmp
rsh-> pwd
```

Execute commands through pipelines:

```bash
rsh-> ls | wc -l
rsh-> ls | grep Cargo | wc -l
rsh-> seq 1000000 | wc -l
```

Exit the shell:

```bash
rsh-> exit
```

You can also press `Ctrl+D` to exit.

## Running Tests

Run the integration and project tests with:

```bash
cargo test
```

Check formatting:

```bash
cargo fmt --all -- --check
```

Run Clippy:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Build the optimized release binary:

```bash
cargo build --release
```

## Current Limitations

`rsh` is intentionally small and does not aim to provide full POSIX shell compatibility.

Currently unsupported features include:

- Quoted arguments and escaped spaces
- Environment variable expansion
- Input/output redirection
- Command substitution
- Shell scripting and control-flow constructs
- Background process execution

The parser currently uses basic whitespace-based argument parsing and supports pipelines separated by `|`.

## Project Goals

This project is an exploration of systems programming in Rust, particularly:

- Process creation and management
- Inter-process communication
- File descriptors and standard streams
- Concurrent pipeline execution
- Command parsing and error handling

## License

This project is licensed under the [MIT License](LICENSE).