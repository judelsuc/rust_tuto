# Mini Project Exercises

Try these exercises to extend your To-Do List app or deepen your Rust skills:

1. **Add Task Priority**
   - Modify the `Task` struct to include a priority (e.g., Low, Medium, High) using an enum.
   - Allow the user to set priority when adding a task, and display it when listing tasks.

2. **Remove a Task**
   - Add a command to remove a task by its number.

3. **Edit a Task Description**
   - Allow the user to update the description of an existing task.

4. **Save and Load Tasks**
   - Implement saving the task list to a file and loading it back on startup (hint: use `serde` and `serde_json`).
   - **Help: Installing and Using Serde**
     - Add serde and serde_json to your `Cargo.toml` dependencies:
       ```toml
       serde = { version = "1.0", features = ["derive"] }
       serde_json = "1.0"
       ```
       Or use the command line:
       ```
       cargo add serde --features derive
       cargo add serde_json
       ```
     - In your Rust code, import the macros and traits:
       ```rust
       use serde::{Serialize, Deserialize};
       ```
     - Add `#[derive(Serialize, Deserialize)]` to your structs/enums to enable (de)serialization.
     - Use `serde_json::to_string` to serialize and `serde_json::from_str` to deserialize your data.

5. **Mark All as Done**
   - Add a command to mark all tasks as done at once.

6. **List Only Undone Tasks**
   - Add a command to list only tasks that are not yet done.

7. **Add Due Dates**
   - Extend the `Task` struct to include an optional due date (as a string or chrono date).

---

Feel free to invent your own features or refactor the code for better modularity and error handling!