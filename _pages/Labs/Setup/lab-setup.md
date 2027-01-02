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
    - weight: 10
      description: GitHub Account and Repository
      preemerging: No repository exists
      beginning: A repository exists but is not named cs173-labs or is not reachable by the grader
      progressing: The repository is named correctly and reachable, with a minor setup issue
      proficient: The repository cs173-labs exists, is reachable, and was created empty and then pushed to
    - weight: 10
      description: git Identity and Commit History
      preemerging: No commits exist
      beginning: Only one commit exists, or messages say nothing (such as stuff)
      progressing: At least three commits exist, with a few unhelpful messages
      proficient: At least three small commits exist, and every message says what changed
    - weight: 10
      description: ssh Key Setup
      preemerging: Work was not pushed over ssh
      beginning: Work was pushed over ssh, but the key was shared or committed
      progressing: Work was pushed over ssh with the private key kept private
      proficient: Work was pushed over ssh, the private key never left the machine, and git remote -v shows a git@github.com address
    - weight: 10
      description: vim
      preemerging: notes.txt is missing
      beginning: notes.txt exists but was clearly not written in vim
      progressing: notes.txt exists and the README describes saving and quitting
      proficient: notes.txt was written in vim and the README answers the vim question with the modes explained
    - weight: 10
      description: Rust Hello Program
      preemerging: No Rust project exists
      beginning: A Rust project exists but does not run
      progressing: The project runs but does not greet you by name
      proficient: hello/ runs with cargo run and greets you by name, without a committed target/ folder
    - weight: 10
      description: Python Programs
      preemerging: No Python programs exist
      beginning: One Python program exists, or one does not run
      progressing: Both programs run, but total.py does not print 5050
      proficient: py/hello.py greets you by name and py/total.py prints 5050
    - weight: 10
      description: Understanding (README Questions)
      preemerging: The README does not answer the questions
      beginning: One or two questions are answered, with no reason given
      progressing: Most questions are answered correctly
      proficient: All five questions are answered correctly in your own words, with reasons
    - weight: 5
      description: Submitted on time
      preemerging: Not submitted before it closes, 10 days after the due date.
      beginning: Submitted two or more days late, before it closes. The 10% per day late penalty also applies.
      progressing: Submitted up to one day late. The 10% late penalty also applies.
      proficient: Submitted on or before the due date and time.
    - weight: 5
      description: "Submission Logistics: All Files Included"
      preemerging: "Several required files are missing, so your work cannot be run or graded"
      beginning: "One or two required files are missing, and you had to be asked for them"
      progressing: "You included every required file but one minor item (such as the README or a test file)"
      proficient: "Every file the instructions list is in your repository, and you submitted the repository address as directed"
    - weight: 5
      description: "Submission Logistics: Nothing Extraneous"
      preemerging: "Your repository holds build output, editor files, secrets, or copied code that is not yours"
      beginning: "You committed build output or stray files (such as target/, __pycache__/, or .DS_Store)"
      progressing: "You included one unneeded file"
      proficient: "You committed only the requested files, and .gitignore keeps build output and editor files out"
    - weight: 5
      description: Documentation
      preemerging: "You included no README and no comments"
      beginning: "Your README or comments exist but do not describe your work"
      progressing: "Your README describes your work and answers most questions, and your comments mostly restate the code"
      proficient: "Your README describes what you did and how to run it and answers every question, your comments explain the non-obvious steps, and every function has a doc comment"
    - weight: 5
      description: Organization and Naming
      preemerging: "Files and folders are named so that their purpose cannot be told"
      beginning: "Names are inconsistent, or files are in the wrong folders"
      progressing: "Most of your names are descriptive, and a few depart from your own convention or from names the instructions give"
      proficient: "Your files, folders, functions and variables use the names the instructions give, and your other names are descriptive and follow one reasonable convention of your choosing (Rust conventions are a good choice but are not required), and your repository is easy to navigate"
    - weight: 5
      description: Code Style
      preemerging: "Your code is not formatted and departs significantly from the style guide"
      beginning: "Your code is only partly formatted"
      progressing: "Your code is formatted with cargo fmt, except in one or two places"
      proficient: "Your code is formatted with cargo fmt, has no compiler or linter warnings, and follows the course style guide"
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
