<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-setup.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->

# Lab 1 Walk-Through: GitHub, ssh, vim, Rust, and Python

By the end of this lab you will have a GitHub account, a repository you can push to without typing a password, a text editor you can get out of, and a Rust and a Python program that you ran yourself. These are the tools you will use every week for the rest of the course, so it is worth going slowly here.

**What you will be able to do**

- Make a GitHub repository and put work in it with `git`.
- Make an ssh key and use it to talk to GitHub.
- Open, edit, save, and quit a file in `vim`.
- Install Rust and Python and run a first program in each.
- Turn in work by pushing a commit.

**How to follow along.** Open a terminal beside this page and type every command yourself. On macOS or Linux, use the Terminal app. On Windows, use WSL (Ubuntu). If your laptop will not cooperate, open a Codespace on your course repository; it is a Linux machine in your browser, and every step below works there too. A line that starts with `$` is a command: type everything after the `$`. The lines under it are what the computer prints back, and yours may differ in small ways, like your username.

> This walk-through gets less hand-holding as it goes. Parts 1 to 4 give you every command. Parts 5 and 6 give you a skeleton with blanks. Part 7 gives you only the goal. That is on purpose: you are learning to do this without me.

# Part 1: A Repository on GitHub

## Discuss

Where does your work live? On one laptop, it can be lost when the laptop is. A *repository* (repo) is a folder whose history `git` keeps, and GitHub keeps a copy of it on a server. Turning in an assignment in this course means pushing a commit to your repo. What is the difference between `git` and GitHub? Talk with your neighbor for a minute before you read on.

## Do

1. Go to <https://github.com> and make an account if you do not have one. Pick a username you would be happy to put on a resume.
2. Click **New repository**. Name it `cs173-labs`. Leave it public unless told otherwise. Do **not** add a README, a `.gitignore`, or a license; leave the repository empty. Click **Create repository**.
3. Open a terminal and tell `git` who you are. Use the same email address as your GitHub account:

```bash
$ git config --global user.name "Your Name"
$ git config --global user.email "you@example.com"
$ git config --global init.defaultBranch main
```

`git` is the program on your machine. GitHub is a website that stores repos. They work together, but you can use `git` with no GitHub at all.

Which one stores the history of your files on your own laptop?

[( )] GitHub
[(X)] git
[( )] ssh

# Part 2: Make Your Own Commit Locally

## Discuss

A *commit* is a snapshot you name. You decide when to take one. Why might you want many small commits instead of one big one at the end of the week?

## Do

First, make a repo on your own machine, so you see that `git` works without the internet:

```bash
$ mkdir cs173-labs
$ cd cs173-labs
$ git init
$ printf '# CS173 labs\nMy lab work for CS173.\n' > README.md
$ printf 'target/\n__pycache__/\n' > .gitignore
$ git add README.md .gitignore
$ git commit -m "Add README"
$ git log --oneline
```

The `.gitignore` file lists things `git` should not track: `target/` is where Rust puts files it builds, and `__pycache__/` is where Python puts its caches. You never want those in a repo.

`git add` chooses which changes go into the next snapshot. `git commit` takes it. `git log --oneline` shows the snapshots, newest first. `git status` tells you what has changed since the last one; run it often.

What does `git add` do?

[( )] Saves the snapshot
[(X)] Chooses what goes into the next snapshot
[( )] Uploads files to GitHub

# Part 3: ssh Keys

## Discuss

To push to GitHub, you have to prove who you are. A password works, but you would type it all day. An *ssh key* is a pair of files: a **private key** that never leaves your machine, and a **public key** that you give to GitHub. When you connect, GitHub sends a challenge that only the private key can answer. Why is it safe to paste the public key into a website, but never the private one?

## Do

```bash
$ ssh-keygen -t ed25519 -C "you@example.com"
```

Press Enter to accept the default file. A passphrase is a good idea: it protects the key if someone gets your laptop. This makes two files in `~/.ssh`: `id_ed25519` (private) and `id_ed25519.pub` (public). Show the public one:

```bash
$ cat ~/.ssh/id_ed25519.pub
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA... you@example.com
```

Now give it to GitHub: **Settings**, then **SSH and GPG keys**, then **New SSH key**. Paste the whole line and save. Then test the connection:

```bash
$ ssh -T git@github.com
Hi your-username! You've successfully authenticated, but GitHub does not provide shell access.
```

The first time, `ssh` asks if you trust the server. Check that the fingerprint matches the one GitHub publishes in its documentation, then type `yes`.

**Never** paste `id_ed25519` (no `.pub`) anywhere, and never commit it to a repo. If you think you did, delete the key from GitHub and make a new one.

Which file do you paste into GitHub?

[( )] `id_ed25519`
[(X)] `id_ed25519.pub`

# Part 4: Connect the Repos and Push

## Do

Connect your local repo to the one you made on GitHub, and push. In this step, replace `your-username` with your GitHub username.

```bash
$ git remote add origin git@github.com:your-username/cs173-labs.git
$ git branch -M main
$ git push -u origin main
```

Refresh the page on GitHub. Your commit is there. From now on, `git push` sends your new commits, and `git pull` brings down changes. If you work on two machines, or in a Codespace, `git pull` before you start and `git push` when you finish.

Reading the messages `git` prints is a skill. If a command fails, read the whole message: `git` usually says what to do next.

# Part 5: vim

## Discuss

`vim` is a text editor that runs inside the terminal. It is on nearly every server you will ever log in to, which is why you need to know a little of it. It has *modes*: in **normal** mode, keys are commands; in **insert** mode, keys type text. Most beginners get stuck because they type text while in normal mode. How would you know which mode you are in?

## Do

```bash
$ vim notes.txt
```

Follow these steps exactly:

| Press | What happens |
|-|-|
| `i` | Enter insert mode. `-- INSERT --` shows at the bottom. |
| type a line of text | The text appears. |
| `Esc` | Back to normal mode. |
| `:wq` then Enter | Write (save) the file and quit. |

These commands are enough to start. If you get lost, press `Esc` a couple of times, then type `:q!` and Enter to quit without saving.

Open `notes.txt` again and try these in normal mode:

| Press | What happens |
|-|-|
| `h` `j` `k` `l` | Move left, down, up, right (the arrow keys work too). |
| `o` | Open a new line below and enter insert mode. |
| `dd` | Delete the current line. |
| `yy` then `p` | Copy the current line, then paste it below. |
| `u` | Undo. |
| `/word` then Enter | Search for `word`; `n` jumps to the next match. |
| `gg` and `G` | Jump to the top and the bottom of the file. |

If you want more practice, type `vimtutor` in your terminal. It takes about half an hour and is worth it.

You are in insert mode and want to save and quit. What do you press?

[( )] `:wq` and Enter
[(X)] `Esc`, then `:wq` and Enter
[( )] `Ctrl+C`

# Part 6: Rust

## Discuss

Rust is a *compiled* language: you write a source file, a program called the *compiler* turns it into a program the machine can run, and then you run that. Python, which you meet after this, is usually *interpreted*: one program reads your file and does what it says. What do you gain by having a compiler read your code before it ever runs?

## Do

Install Rust with `rustup`, the official installer. On macOS, Linux, or WSL:

```bash
$ curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Choose the default installation, then close and reopen your terminal, so that your shell picks up the new `PATH`. Check it:

```bash
$ rustc --version
$ cargo --version
```

Each prints a version number. `rustc` is the compiler. `cargo` is the tool that makes projects, builds them, runs them, and (later) tests them. You will use `cargo` far more than `rustc`.

Make your first project inside your repo (this part is given in full):

```bash
$ cd cs173-labs
$ cargo new hello
$ cargo run
Hello, world!
```

Open `hello/src/main.rs` in `vim` and change the message so that it greets you by name. Run `cargo run` again. Then commit your work. Fill in the blanks:

```bash
$ git status
$ git add ______
$ git commit -m "______"
$ git push
```

Hint: a good commit message says what changed, such as "Add Rust hello program". Why do we not `git add target`?

# Part 7: Python

## Do

Python may already be on your machine. Check:

```bash
$ python3 --version
```

If you get an error, install it: on macOS, `brew install python`; on Ubuntu or WSL, `sudo apt install python3 python3-venv`; on Windows, use WSL. Then make a program in your repo. Your goal, with no skeleton this time:

1. Make a folder `py` in `cs173-labs`.
2. In `vim`, write a file `py/hello.py` that prints a line that greets you by name.
3. Run it with `python3 py/hello.py`.
4. Add a second program, `py/total.py`, that adds up the whole numbers from 1 to 100 and prints the total. Check yourself: the answer is 5050.
5. Commit with a message that says what you did, and push.

Not sure how to start? Python's `range(1, 101)` gives the numbers 1 through 100, `sum()` adds them, and `print()` prints. Look back at how you ran the Rust program if you need a model.

# Part 8: Check Your Work

## Discuss

Open your repository on GitHub in a browser, not in the terminal. Does it show the files you expect? Would a classmate who cloned it get the same files? That is what the instructor sees when you turn in a lab.

## Do

In a terminal, run these, and read each answer before moving on:

```bash
$ git status
$ git log --oneline
$ git remote -v
```

- `git status` should say your branch is up to date with `origin/main` and that there is nothing to commit.
- `git log --oneline` should show at least three commits: the README, the Rust program, and the Python program.
- `git remote -v` should show an address that begins with `git@github.com:`, which means you are pushing over ssh.

Then fill in the questions in the lab page and turn in your repository's address. If something does not match, that is fine: bring the exact message to office hours, along with what you tried.
