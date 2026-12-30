# aidark-shell

A lightweight, interactive command-line shell written in Rust. Built to explore process spawning, Unix pipelines, standard I/O redirection, and environment management using only the Rust standard library.

## Features

- **Dynamic Prompt:** Displays your current directory right in the prompt (e.g., `aidark-shell@src/ > `) and updates automatically after `cd`.
- **Command Execution:** Spawns external commands with arguments via `std::process::Command`.
- **Pipelines (`|`):** Chains multiple commands together using `Stdio::piped()` and `Stdio::inherit()`.
- **Built-in Commands:**
  - `cd [path]` — Changes the working directory (defaults to `/` if no path is provided).
  - `exit` — Cleanly exits the shell.
- **Error Handling:** Gracefully handles empty lines, invalid commands, and failed directory changes without crashing the shell.

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (Edition 2021 or newer)
- Cargo (included with Rust)

### Build and Run

```bash
git clone [https://github.com/](https://github.com/)<your-username>/<your-repo>.git
cd <your-repo>
cargo run