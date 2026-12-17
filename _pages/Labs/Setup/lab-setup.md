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
    - weight: 7
      description: "Creates a GitHub repository named cs173-labs and submits its address"
      preemerging: "No repository exists"
      beginning: "A repository exists, but it has another name or is empty"
      progressing: "The repository is named cs173-labs and holds work, but the address submitted is incomplete"
      proficient: "The repository is named cs173-labs, holds your work, and its address opens"
    - weight: 6
      description: "Sets git name and email, and commits a README and a .gitignore"
      preemerging: "No README or .gitignore is committed"
      beginning: "One of the two is committed"
      progressing: "Both are committed, but .gitignore lacks target/ or __pycache__/"
      proficient: "README.md and a .gitignore listing target/ and __pycache__/ are committed, with your name and email on the commits"
    - weight: 10
      description: "Makes an ed25519 key pair, adds the public key to GitHub, and pushes over ssh"
      preemerging: "Work was not pushed to GitHub"
      beginning: "Work was pushed over https with a password or token, not ssh"
      progressing: "Work was pushed over ssh, but the remote or key setup is incomplete (for example, ssh -T was not checked)"
      proficient: "The public key is on GitHub, ssh -T git@github.com succeeds, and the origin remote is a git@github.com: address"
    - weight: 8
      description: "Keeps the private key private"
      preemerging: "The private key was committed or shared"
      beginning: "The private key was copied to another place or into a message, but not committed"
      progressing: "The private key stayed in place, but the .pub file or a key file was committed by mistake"
      proficient: "Only the public key was shared, and no key file is anywhere in the repository"
    - weight: 6
      description: "Adds GitHub as the origin remote and pushes the main branch"
      preemerging: "No remote is set up"
      beginning: "A remote exists, but nothing is pushed"
      progressing: "The work is pushed, but to a branch other than main, or the local branch is behind origin/main"
      proficient: "origin is set, main is pushed, and git status says the branch is up to date with origin/main"
    - weight: 8
      description: "Has at least three commits, each with a message that says what changed"
      preemerging: "The repository has one commit or none"
      beginning: "Two commits, or three with messages such as update or stuff"
      progressing: "Three or more commits, but one message does not say what changed"
      proficient: "Three or more commits made in small steps, and every message says what changed"
    - weight: 6
      description: "Writes notes.txt in vim and commits it"
      preemerging: "notes.txt is not in the repository"
      beginning: "notes.txt is present, but it is empty or has one line"
      progressing: "notes.txt has several lines, but it was not committed as its own step"
      proficient: "notes.txt has several lines written in vim and is committed"
    - weight: 10
      description: "Rust: makes the hello project with cargo new, changes the message to greet you, and commits it"
      preemerging: "There is no hello project"
      beginning: "The project exists, but it does not run or it still prints the default message"
      progressing: "The project runs and greets you, but Cargo.toml or src/main.rs is missing from the commit"
      proficient: "hello/ has Cargo.toml and src/main.rs, cargo run greets you, and target/ is not tracked"
    - weight: 8
      description: "Python: py/hello.py runs, and py/total.py prints the sum of 1 to 100 (5050)"
      preemerging: "No Python files are present"
      beginning: "One of the two files is present and runs"
      progressing: "Both files are present, but total.py prints a wrong sum or hello.py fails"
      proficient: "Both files run, and python3 py/total.py prints 5050"
    - weight: 6
      description: "Answers the five README questions in your own words (git and GitHub, private key, vim normal mode, cargo, .gitignore)"
      preemerging: "The README does not answer the questions"
      beginning: "One or two questions are answered"
      progressing: "Four or five are answered, with an error in one answer"
      proficient: "All five are answered correctly in your own words"
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days after the due date, not submitted before the 10 day lock, or turned in during finals week"
      beginning: "Submitted 2 to 5 days after the due date, so the 10% per day late penalty applies"
      progressing: "Submitted within one day after the due date, so one 10% late penalty applies"
      proficient: "Submitted on or before the due date and time"
    - weight: 4
      description: "Submission logistics"
      preemerging: "Nothing was submitted, or the address does not open"
      beginning: "The submission is a screenshot, a ZIP, or text that is not a repository address"
      progressing: "The repository address is submitted, with one slip: it is the GitHub home page, or it needs a sign in to open"
      proficient: "The repository address (https://github.com/your-username/cs173-labs) is submitted once, and it opens"
    - weight: 5
      description: "Documentation"
      preemerging: "The README is blank or missing"
      beginning: "The README gives only the answers, with no note on what each program does or how to run it"
      progressing: "The README answers the questions and tells how to run one of the two programs"
      proficient: "The README answers every question, says what each program does, and tells how to run both (cargo run and python3 py/total.py)"
    - weight: 3
      description: "All required files included"
      preemerging: "Most of README.md, notes.txt, hello/, py/hello.py and py/total.py are missing"
      beginning: "About half of the required items are present"
      progressing: "All but one required item is present"
      proficient: "README.md, notes.txt, hello/ (with Cargo.toml and src/main.rs), py/hello.py and py/total.py are all present"
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "Build output and key files fill the repository"
      beginning: "target/ or __pycache__/ is tracked, or an editor or OS file is committed"
      progressing: "One stray item is committed (for example one .DS_Store or one swap file)"
      proficient: "The repository holds only the required items, with no target/, __pycache__/, key files, or editor and OS files"
    - weight: 3
      description: "Organization"
      preemerging: "All files sit in one folder with no structure"
      beginning: "Some files are in folders, but hello/ or py/ is wrong"
      progressing: "hello/ and py/ are in place, with one file misplaced"
      proficient: "README.md, notes.txt, hello/ and py/ are in the layout the page asks for, and the repository root has nothing else"
    - weight: 3
      description: "Naming"
      preemerging: "Names do not follow the directions"
      beginning: "The repository, files or branch have several wrong names"
      progressing: "One name is wrong (for example Hello.py or master instead of main)"
      proficient: "The repository is cs173-labs, the files and folders are named exactly as listed, and the branch is main"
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
