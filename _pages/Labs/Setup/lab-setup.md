---
layout: assignment
permalink: /Labs/Setup
title: "CS173: Intro to Computer Science - Lab 1: Setting Up Your Tools"

info:
  coursenum: CS173
  points: 100
  purpose: "To set up the tools you will use all term (GitHub, git, ssh, vim, Rust, and Python), and to turn in work by pushing a commit."
  goals:
    - To create a GitHub repository and push commits to it over ssh
    - To edit, save, and quit a file in vim
    - To install Rust and Python and to run a first program in each
  rubric:
    - weight: 50
      description: Setup and Working Programs
      preemerging: The repository is missing, or neither program runs
      beginning: The repository exists, but only one program is present, or a program does not run
      progressing: Both programs run and are in the repository, but a commit is missing, has an unhelpful message, or tracked files that should be ignored
      proficient: Both programs run, the repository has at least three commits with messages that say what changed, and no build files are tracked
    - weight: 30
      description: Terminal and Version Control Practice
      preemerging: Work was not pushed to GitHub
      beginning: Work was pushed, but over a password or with a key that was shared or committed
      progressing: Work was pushed over ssh with a private key kept private, with a minor gap in the commit history
      proficient: Work was pushed over ssh, the private key stayed private, and the history reads as a sequence of small, named steps
    - weight: 20
      description: Writeup and Submission
      preemerging: An incomplete submission is provided, or the README file is blank
      beginning: The repository address is submitted, but the README does not answer the questions
      progressing: The README answers most of the questions
      proficient: The README answers every question in your own words and gives the repository address
  readings:
    - rtitle: "Lab 1 Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-setup.md"
    - rtitle: "Working in the Terminal (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-Exercises/main/Terminal/liascript-terminal.md"
  questions:
    - "What is the difference between git and GitHub?"
    - "Which of your two ssh key files is private, and why must it never be shared?"
    - "What happens if you press keys in vim's normal mode as though you were typing text?"
    - "What does cargo do that rustc alone does not?"
    - "Why do we put target/ and __pycache__/ in .gitignore?"

tags:
  - setup
  - git

---

## Purpose

Every program you write this term lives in a Git repository on GitHub, and you turn work in by pushing it. This lab sets that up, and gives you a first Rust program and a first Python program, so that every later lab starts from a working machine.

## What to Do

Open the [walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-setup.md) beside a terminal and work through it in order. It gives you less help as it goes, so here is the plan at a glance:

1. **GitHub and a repository.** Make an account and an empty repository named `cs173-labs`. Set your name and email in `git`.
2. **Your first commits.** Make the repository on your machine, add a README and a `.gitignore`, and commit.
3. **ssh.** Make an ed25519 key pair, add the public key to GitHub, and check it with `ssh -T git@github.com`.
4. **Connect and push.** Add GitHub as the `origin` remote and push the `main` branch.
5. **vim.** Open `notes.txt`, add a few lines, save, and quit. Practice `dd`, `yy`, `p`, `u`, and `/`. Commit the file.
6. **Rust.** Install Rust, make the `hello` project with `cargo new hello`, change the message so that it greets you, and commit it.
7. **Python.** Make `py/hello.py` and `py/total.py`. The second program prints the sum of the whole numbers from 1 to 100, which is 5050. Commit and push.

If your laptop will not cooperate, open a Codespace on your repository. It has `git`, `vim`, Python, and Rust ready to use, and everything above works there.

## What to Turn In

Push your work, then submit the address of your repository (it looks like `https://github.com/your-username/cs173-labs`). Your repository must contain:

- `README.md`, with your answers to the questions below
- `notes.txt`, written in `vim`
- `hello/`, the Rust project (with its `Cargo.toml` and `src/main.rs`, and without `target/`)
- `py/hello.py` and `py/total.py`

Answer these questions in your `README.md`:

- What is the difference between `git` and GitHub?
- Which of your two ssh key files is private, and why must it never be shared?
- What happens if you press keys in vim's normal mode as though you were typing text?
- What does `cargo` do that `rustc` alone does not?
- Why do we put `target/` and `__pycache__/` in `.gitignore`?

## How It Is Graded

The rubric below counts the working programs, your use of the terminal and version control, and your README. Labs may be revised until the Friday of the week they are due.

## Self-Check

Before you submit, check each item:

- [ ] `git status` says there is nothing to commit and the branch is up to date with `origin/main`.
- [ ] `git log --oneline` shows at least three commits, each with a message that says what changed.
- [ ] `git remote -v` shows an address that begins with `git@github.com:`.
- [ ] `cargo run` inside `hello` greets you, and `python3 py/total.py` prints `5050`.
- [ ] The private key (`id_ed25519`, with no `.pub`) is not in your repository.
