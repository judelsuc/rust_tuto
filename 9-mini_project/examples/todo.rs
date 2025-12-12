// Mini Project: Command-Line To-Do List
// A simple example implementation

use std::io;

// The derive attribute automatically implements the specified traits for the struct.
// Here, #[derive(Debug)] allows instances of Task to be formatted using {:?}, useful for debugging.
#[derive(Debug)] 
struct Task {
    description: String,
    done: bool,
}

impl Task {
    fn new(description: String) -> Self {
        Task { description, done: false }
    }
    fn mark_done(&mut self) {
        self.done = true;
    }
}

fn main() {
    let mut tasks: Vec<Task> = Vec::new();
    loop {
        println!("\nCommands: add, list, done, exit");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let command = input.trim();
        match command {
            "add" => {
                println!("Enter task description:");
                let mut desc = String::new();
                io::stdin().read_line(&mut desc).expect("Failed to read line");
                tasks.push(Task::new(desc.trim().to_string()));
                println!("Task added.");
            },
            "list" => {
                for (i, task) in tasks.iter().enumerate() {
                    let status = if task.done { "[x]" } else { "[ ]" };
                    println!("{}: {} {}", i + 1, status, task.description);
                }
            },
            "done" => {
                println!("Enter task number to mark as done:");
                let mut num = String::new();
                io::stdin().read_line(&mut num).expect("Failed to read line");
                if let Ok(idx) = num.trim().parse::<usize>() {
                    if idx > 0 && idx <= tasks.len() {
                        tasks[idx - 1].mark_done();
                        println!("Task marked as done.");
                    } else {
                        println!("Invalid task number.");
                    }
                } else {
                    println!("Please enter a valid number.");
                }
            },
            "exit" => break,
            _ => println!("Unknown command."),
        }
    }
    println!("Goodbye!");
}
