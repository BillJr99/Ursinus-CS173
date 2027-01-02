---
layout: assignment
permalink: /Labs/Containers
title: "CS173: Intro to Computer Science - Lab 2: Running Your Projects in a Container"

info:
  coursenum: CS173
  points: 100
  purpose: "To run Rust and Python inside one course container, so that every project runs the same way on every machine."
  goals:
    - To install Docker and run a first container with --rm
    - To build the course image from a Dockerfile and run it on a project folder
    - To run cargo and python inside the container and see what persists
    - To open the same image in a Codespace
  rubric:
    - weight: 10
      description: Docker Works
      preemerging: Docker is not installed and no alternative is used
      beginning: Docker runs, but the commands are not recorded
      progressing: The hello-world command is recorded, with a minor error
      proficient: docker --version and the hello-world run are recorded with --rm
    - weight: 10
      description: Course Image Built
      preemerging: No Dockerfile exists
      beginning: A Dockerfile exists but the image does not build
      progressing: The image builds, but a tool the course needs is missing
      proficient: The Dockerfile builds as cs173 and holds Rust, Python, pytest, ruff, numpy, matplotlib, rustfmt, clippy, gdb and vim
    - weight: 10
      description: Rust in the Container
      preemerging: No Rust project exists
      beginning: A Rust project exists but does not run in the container
      progressing: cargo new and cargo run work in the container, with one flag unexplained
      proficient: cargo new and cargo run work in the container, and the hello program greets you by name
    - weight: 10
      description: Python in the Container
      preemerging: No Python program exists
      beginning: A Python program exists but does not run in the container
      progressing: One Python program runs in the container
      proficient: py/hello.py greets you by name and py/total.py prints 5050, both in the container
    - weight: 10
      description: Persistence and Isolation
      preemerging: The question is not answered
      beginning: The README says files stay, without saying what does not
      progressing: The README explains what stays and what does not, with one error
      proficient: The README explains that the shared repository stays and everything installed in the container is gone, using the demo
    - weight: 5
      description: run Script
      preemerging: No run script exists
      beginning: A run script exists but does not start the container
      progressing: The run script works, with a minor error
      proficient: The run script shares the repository, starts in the current folder, takes a command, and says so outside the repository
    - weight: 5
      description: Codespace
      preemerging: The image was not opened in a Codespace
      beginning: A Codespace was opened, but not from the course Dockerfile
      progressing: The Codespace opens the course image, with a minor issue
      proficient: The same Dockerfile opens in a Codespace, and the tools are present there
    - weight: 5
      description: Ownership on Linux
      preemerging: Files the container writes are owned by another user
      beginning: The run command has no --user, so files belong to the container user
      progressing: The --user flag is present, with a minor error
      proficient: The run command uses --user "$(id -u):$(id -g)", and files the container writes belong to you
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
  readings:
    - rtitle: "Lab 2 Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-containers.md"
    - rtitle: "Docker: Get Started"
      rlink: "https://docs.docker.com/get-started/"
  questions:
    - "What is the difference between an image and a container?"
    - "Why do we pass --rm, and what would happen without it?"
    - "Which of your files survive the container, and which do not?"
    - "What do the run script's -v and -w flags share and change?"
    - "Why do we run the container as your own user on Linux?"

tags:
  - setup
  - docker
---

## Purpose

In Lab 1 you made a GitHub repository and learned the terminal. This lab gives you one container that holds every tool the course uses, so you never install Rust or Python on your laptop. You build the image once, run it on each project folder, and throw it away when you are done. The same image opens in a Codespace, so a browser is a backup.

## What to Do

Open the [walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-containers.md) beside a terminal and work through it in order. It gives you less help as it goes. Here is the plan:

1. **Install Docker.** Use Docker Desktop on macOS or Windows, and Docker Engine on Linux. On Windows, install Ubuntu on WSL2 first and work from the Ubuntu terminal. Check it with `docker --version`.
2. **Run hello-world.** `docker run --rm hello-world` downloads a tiny image, prints a greeting, and deletes the container. The `--rm` is the important part.
3. **Add the course image.** In your `cs173-labs` repository, make the files `.devcontainer/Dockerfile` and `.devcontainer/devcontainer.json` from the walk-through. Build the image once with `docker build -t cs173 .devcontainer`. Check it with `docker images`.
4. **Make the run script.** Create `run` at the repository root from the walk-through and make it executable with `chmod +x run`. It shares the whole repository and starts in whatever folder you are in.
5. **Put the repository on your PATH.** Add the repository root to `PATH` in `~/.bashrc` and `~/.zshrc`, so `run` works at any depth. Open a new terminal, then check it with `run rustc --version`.
6. **Run a Rust project.** From anywhere in the repository, run `run cargo new hello`. Open `hello/src/main.rs` in `vim` and change the message so that it greets you by name. Then `cd hello` and run `run cargo run`.
7. **Run a Python program.** Make `py/hello.py` and `py/total.py` in `vim`. Then `cd py` and run `run python3 hello.py` and `run python3 total.py`.
8. **See what stays.** From `py/`, write a file into the repository and install a small package into the container, then look at both after the container exits. Delete the file you wrote.
9. **Open a Codespace.** Open your repository in a GitHub Codespace built from `.devcontainer/Dockerfile`, so the tools are already there.
10. **Commit.** Add the `.devcontainer` files, `run`, `hello/` and `py/`, then commit and push.

If your laptop will not run Docker at all, a Codespace built from the course Dockerfile is the backup: it *is* the course container, so `run cargo run` runs the command directly.

## What to Turn In

Push your work, then submit the address of your repository (it looks like `https://github.com/your-username/cs173-labs`). Your repository must contain:

- `.devcontainer/Dockerfile` and `.devcontainer/devcontainer.json`
- `run`
- `hello/`, the Rust project (with its `Cargo.toml` and `src/main.rs`, and without `target/`)
- `py/hello.py` and `py/total.py`
- `README.md`, with a **Container proof** section and your answers to the questions below

The **Container proof** section is what the rubric grades. Paste, with each command shown above its output:

- `docker --version`
- the `docker run --rm hello-world` greeting
- the tool versions from the image: `rustc`, `cargo`, `python3`, `pytest`, `ruff`, `numpy`, `matplotlib`, `rustfmt`, `clippy`, `gdb` and `vim`
- the same tool versions from inside the Codespace

Answer these questions in your `README.md`:

- What is the difference between an image and a container?
- Why do we pass `--rm`, and what would happen without it?
- Which of your files survive the container, and which do not?
- What do the run script's `-v` and `-w` flags share and change?
- Why do we run the container as your own user on Linux?

## How It Is Graded

The rubric counts your Docker install, the course image, your Rust and Python runs, your explanation of what persists, your `run` script, and your submission. Labs may be revised until the Friday of the week they are due.

## Self-Check

- [ ] `docker run --rm hello-world` prints `Hello from Docker!`.
- [ ] `docker images` lists `cs173`.
- [ ] `run` works from the repository root and from a project folder, and says so outside the repository.
- [ ] `run cargo run` inside the container greets you by name.
- [ ] `run python3 py/total.py` inside the container prints `5050`.
- [ ] A file you wrote in the repository is still there after the container exits, and a package you installed is not.
- [ ] The Codespace opens the same image and has `rustc`, `cargo`, `python3`, `pytest`, `ruff`, `numpy`, `matplotlib`, `rustfmt`, `clippy`, `gdb` and `vim`.
- [ ] `git status` says there is nothing to commit, and no `target/` or `__pycache__/` folder is committed.
