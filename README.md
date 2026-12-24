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

## Usage

### Initialize a Repository

Initialize MiniVCS in the current directory:

```bash
mvcs init
```

This creates a `.minivcs` directory containing the repository's internal data.

### Add Files

Stage a file for the next commit:

```bash
mvcs add file.txt
```

### Remove Files

Remove a tracked file from the working directory and staging area:

```bash
mvcs rm file.txt
```

### Check Repository Status

See which files have been added, modified, deleted, or are untracked:

```bash
mvcs status
```

### Commit Changes

Create a new commit with a message:

```bash
mvcs commit -m "Initial commit"
```

### View Commit History

Display the commit history:

```bash
mvcs log
```

### View Differences

Show staged and unstaged file changes:

```bash
mvcs diff
```

### Branches

List existing branches:

```bash
mvcs branch
```

Create a new branch:

```bash
mvcs branch feature
```

### Checkout

Switch to another branch:

```bash
mvcs checkout feature
```

## How It Works

MiniVCS follows a simplified version of Git's internal architecture.

It uses three main concepts:

- **Working Directory** – Contains the actual project files.
- **Index (Staging Area)** – Stores the paths and hashes of files prepared for the next commit.
- **Object Storage** – Stores compressed file contents and commit objects.

### Object Storage

Each file is identified by its SHA-256 hash. This allows MiniVCS to store file contents using a content-addressed storage approach.

Objects are compressed and stored inside `.minivcs/objects/`, organized by the first two characters of their hashes.

### Commits

A commit represents a snapshot of the staged files. Each commit stores:

- Commit message
- Timestamp
- Parent commit hash
- File paths and their corresponding blob hashes

This structure allows MiniVCS to reconstruct previous project snapshots.

### Branches

A branch is a reference to a commit. MiniVCS stores branch references inside `.minivcs/refs/heads/`.

The `HEAD` file identifies the currently checked-out branch.

## Project Structure

```text
.minivcs/
├── HEAD
├── index
├── objects/
│   └── <hash-prefix>/
│       └── <object-hash>
└── refs/
    └── heads/
        └── main
```

## Current Features

- [x] Repository initialization
- [x] File staging
- [x] File removal
- [x] Commit creation
- [x] Commit history
- [x] Repository status tracking
- [x] Staged and unstaged diffs
- [x] Branch creation and listing
- [x] Branch switching
- [x] SHA-256 content-addressed object storage
- [x] Zlib object compression

## Limitations

MiniVCS is an educational project and does not aim to be a complete replacement for Git.

Currently, it does not support:

- Remote repositories
- Merging branches
- Conflict resolution
- Binary-aware diff generation
- `.gitignore`-style ignore rules