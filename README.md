# MiniVCS

A lightweight, local version control system written in Rust, built as a learning project to understand how Git-like version control systems work internally.

MiniVCS is designed to manage project snapshots, track file changes, restore previous versions, and support independent branches without requiring a server or network connection.

## Project Goals

- Understand the internal concepts behind version control systems.
- Learn Rust through a practical project.
- Implement content-addressed storage using SHA-256.
- Manage snapshots, commits, and branches.
- Build a command-line tool that works locally.

## Technologies

- **Rust** – Main programming language
- **clap** – Command-line argument parsing
- **anyhow** – Error handling
- **sha2** – SHA-256 hashing
- **flate2** – Data compression
- **serde / serde_json** – Serialization
- **walkdir** – Directory traversal
- **similar** – File diff generation
- **tempfile** – Temporary files and testing

## Installation

Clone the repository:

```bash
git clone https://github.com/nihad1213/minivcs.git
cd minivcs
```

Install MiniVCS globally:

```bash
chmod +x install.sh
./install.sh
```

The installation script builds the project in release mode and copies the executable to `~/.local/bin/mvcs`.

Make sure `~/.local/bin` is included in your `PATH`.

After installation, you can use `mvcs` from any directory.