use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

fn main() {
    loop {
        // 1. Print the prompt
        print!("> ");
        io::stdout().flush().unwrap();

        // 2. Read the user input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        // 3. Parse the command and arguments
        // `split_whitespace` handles multiple spaces and trims the string
        let mut parts = input.trim().split_whitespace();
        let command = parts.next();
        let args = parts;

        // 4. Execute the command
        match command {
            // Built-in command: 'cd'
            // Changing directories must be done by the parent process
            Some("cd") => {
                // Default to root "/" if no directory is provided
                let new_dir = args.clone().next().unwrap_or("/");
                let root = Path::new(new_dir);
                if let Err(e) = env::set_current_dir(&root) {
                    eprintln!("cd: {}", e);
                }
            }
            // Built-in command: 'exit'
            Some("exit") => return,
            
            // External commands (ls, cat, echo, etc.)
            Some(cmd) => {
                match Command::new(cmd).args(args).spawn() {
                    Ok(mut child) => {
                        // Wait for the child process to finish before prompting again
                        child.wait().unwrap();
                    }
                    Err(e) => eprintln!("{}: {}", cmd, e),
                }
            }
            // Handle empty input (just pressing Enter)
            None => continue,
        }
    }
}