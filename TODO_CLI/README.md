# 🚀 Rust TODO CLI

[![Rust](https://img.shields.io/badge/rust-stable-brightgreen.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A blazing fast, command-line based TODO application written in Rust. Manage your tasks efficiently with this lightweight and intuitive tool.

## ✨ Features

- **Add Tasks**: Quickly add new tasks to your TODO list
- **List Tasks**: View all your pending tasks with their indices
- **Mark Tasks as Done**: Keep track of completed tasks
- **Delete Tasks**: Remove tasks you no longer need
- **Edit Tasks**: Modify existing tasks as needed
- **Lightweight**: Minimal resource usage
- **Cross-platform**: Works on Windows, macOS, and Linux
- **No Dependencies**: Uses only Rust's standard library

## 🛠️ Prerequisites

- Rust (latest stable version recommended)
- Cargo (Rust's package manager)

## 📦 Installation

### From Source

1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/todo-cli.git
   cd todo-cli
   ```
2. Build in release mode:
   ```bash
   cargo build --release
   ```
3. The binary will be available at `target/release/todo_cli` (or `target\release\todo_cli.exe` on Windows)

### Using Cargo (if published to crates.io)

```bash
cargo install todo-cli
```

### Add to PATH (Optional)

To run the CLI from anywhere, add it to your system's PATH:

**Linux/macOS:**

```bash
sudo cp target/release/todo_cli /usr/local/bin/
```

**Windows:**
Add the `target\release` directory to your system's PATH environment variable.

## 🚀 Usage

### Basic Commands

```bash
# Add a new task
todo add "Your task here"

# List all tasks
todo list

# Mark a task as done (by index)
todo done 0

# Delete a task (by index)
todo delete 0

# Edit an existing task
todo edit 0 "Updated task description"
```

### Examples

```bash
# Add multiple tasks
todo add "Buy groceries"
todo add "Finish project report"

# View all tasks
todo list
# Output:
# [ ] 0: Buy groceries
# [ ] 1: Finish project report

# Mark first task as done
todo done 0

# Edit the second task
todo edit 1 "Submit project report by EOD"
```

### Exit the Application

Press `Ctrl+C` or type `exit` to quit the application.

## 🧠 How It Works

The application is built with performance and simplicity in mind:

- **Command Parsing**: Uses `clap` for robust command-line argument parsing
- **In-Memory Storage**: Tasks are stored in a `Vec<String>` for fast access
- **Error Handling**: Comprehensive error handling for better user experience
- **Minimal Dependencies**: Only depends on `clap` for argument parsing

## 🛠️ Dependencies

- [clap](https://crates.io/crates/clap) - Command Line Argument Parser for Rust

## 🧪 Testing

Run the test suite with:

```bash
cargo test
```

## 📊 Project Structure

```
src/
├── main.rs          # Entry point and command handling
Cargo.toml          # Project manifest
README.md           # This file
```

## 🤝 Contributing

Contributions are what make the open-source community such an amazing place to learn, inspire, and create. Any contributions you make are **greatly appreciated**.

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## 👏 Acknowledgments

- [Rust Programming Language](https://www.rust-lang.org/)
- [clap](https://github.com/clap-rs/clap) - Command Line Argument Parser
- [Awesome Rust](https://github.com/rust-unofficial/awesome-rust)

## 🌟 Future Improvements

### High Priority

- [ ] Add persistent storage using a JSON file
- [ ] Implement task priorities (High/Medium/Low)
- [ ] Add due dates and reminders for tasks

### Medium Priority

- [ ] Add task categories/tags
- [ ] Colorful output using ANSI escape codes
- [ ] Search and filter tasks
- [ ] Undo/Redo functionality

### Low Priority

- [ ] Shell completions
- [ ] Export/Import tasks
- [ ] Sync with cloud storage
- [ ] Interactive mode with TUI interface
