---
layout: assignment
permalink: /Labs/DockerTesting
title: "CS173: Intro to Computer Science - Testing in a Container"

info:
  coursenum: CS173
  points: 100
  purpose: "To run your tests inside a throwaway container, so that the result does not depend on whose laptop runs them."
  goals:
    - To explain what a container is and why a test result should not depend on one machine
    - To run cargo test and pytest inside an ephemeral Docker container
    - To write a small Dockerfile that builds and runs a project's tests
  rubric:
    - weight: 5
      description: Docker Works (Part 1)
      preemerging: Docker is not installed and no alternative is used
      beginning: Docker runs, but the commands are not recorded
      progressing: The hello-world command is recorded, with a minor error
      proficient: docker --version and the hello-world run are recorded with --rm
    - weight: 10
      description: Isolation Explained (Part 2)
      preemerging: The isolation demo was not run
      beginning: The demo was run, but the README does not explain it
      progressing: The README explains that the file vanished, without saying what is shared
      proficient: The README explains what a container can and cannot change on your computer, using the demo
    - weight: 15
      description: Rust Tests in a Container (Part 3)
      preemerging: The tests were not run in a container
      beginning: The tests ran in a container without --rm, or without the folder shared
      progressing: The tests ran with --rm and the folder shared, with one flag unexplained
      proficient: The full command is recorded, the tests pass in the container, and each flag is explained
    - weight: 10
      description: Exit Codes
      preemerging: Exit codes are not mentioned
      beginning: The exit code is shown for a passing run only
      progressing: Passing and failing exit codes are shown, without an explanation
      proficient: Both exit codes were observed after a deliberate failure, and the README explains why a program reading the code needs it
    - weight: 10
      description: Dockerfile and .dockerignore (Part 4)
      preemerging: No Dockerfile exists
      beginning: A Dockerfile exists but does not build
      progressing: It builds, but the .dockerignore is missing or the container does not run the tests
      proficient: The Dockerfile builds, runs cargo test, and is paired with a .dockerignore for target/ and .git/
    - weight: 5
      description: Volume versus COPY Explained
      preemerging: The question is not answered
      beginning: The answer states a fact but not the difference
      progressing: The difference is described, with one error
      proficient: The README explains that -v shares live files and COPY bakes a snapshot into the image
    - weight: 10
      description: Python Tests (Part 5)
      preemerging: No Python program exists
      beginning: fizz_buzz.py exists but has no test file
      progressing: Tests exist and run, but cover only one case
      proficient: Tests cover plain, 3, 5 and 15, and pass under pytest
    - weight: 5
      description: Cleanup
      preemerging: Containers or the image were left behind
      beginning: The image was left behind
      progressing: Containers were removed, with a minor leftover
      proficient: docker ps -a is clean and the cs173-tests image was removed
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
    - rtitle: "Testing in Rust with cargo test (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-testing.md"
    - rtitle: "Docker: Get Started"
      rlink: "https://docs.docker.com/get-started/"

tags:
  - testing
  - docker

---

## Purpose

"It works on my machine" is the most expensive sentence in software. A test that passes for you and fails for someone else is not telling you much, and the usual cause is a difference between the two machines: a different version of a compiler, a leftover file, a setting you forgot you changed. A *container* fixes this. It is a small, clean Linux system that starts from a known recipe, runs your program, and is thrown away when it finishes. In this lab, you will run your unit tests inside one.

You will need the `unit_testing_sample` project from the [Unit Testing lab](UnitTesting), with its tests, in your `cs173-labs` repository. This lab gives you less help as it goes: Parts 1 to 3 give you every command, Part 4 gives you a file with blanks, and Part 5 gives you only the goal.

## What to Do

### Part 1: Check That Docker Works (given in full)

Install Docker if you do not have it: Docker Desktop on macOS or Windows, or `sudo apt install docker.io` on Ubuntu (then log out and back in). A Codespace usually has it ready. Then run:

```bash
docker --version
docker run --rm hello-world
```

The second command downloads a tiny image the first time, starts a container from it, prints a greeting, and removes the container. **The `--rm` flag is the important part: it deletes the container when it exits, so nothing piles up.**

### Part 2: See the Isolation (given in full)

A container has its own file system. Prove it. This command makes a file inside a container, and lists it there:

```bash
docker run --rm rust:1-bookworm sh -c 'echo hi > /scratch.txt; ls /scratch.txt'
```

It prints `/scratch.txt`. Now look for that file on your own computer:

```bash
ls /scratch.txt
```

It says that there is no such file. The container, and everything it wrote, is gone. **In your README, explain what this tells you about what a container can and cannot change on your computer.**

### Part 3: Run Your Tests in a Container (given in full)

Go to the folder that holds your `unit_testing_sample` project (the one with `Cargo.toml`), and run:

```bash
docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD":/work -w /work rust:1-bookworm cargo test
```

Read it one piece at a time:

| Piece | What it does |
|-|-|
| `docker run --rm` | Start a container, and delete it when it ends. |
| `--user "$(id -u):$(id -g)"` | Run as you, so files the container writes belong to you and not to the administrator. (On macOS and Windows with Docker Desktop you can leave this out.) |
| `-e HOME=/tmp` | Give the container a home folder it can write to. |
| `-v "$PWD":/work` | Share your current folder with the container as `/work`. This is the one thing the container can see of your computer. |
| `-w /work` | Start in that folder. |
| `rust:1-bookworm` | The image: a Linux system with Rust already installed. |
| `cargo test` | The command to run inside. |

The first run downloads the image, and the later ones start in a moment. Check the result with `echo $?`. A `0` means the tests passed. Anything else means that something failed, which is how a computer, rather than a person, reads the answer. **In your README, give the command that you ran, and explain why the exit code matters.**

Now break something on purpose: change one expected value in a test, run the command again, and look at `echo $?`. Put the test back.

### Part 4: Write a Dockerfile (blanks)

Typing that long command is tedious, so we write the recipe down in a file named `Dockerfile` in the same folder as `Cargo.toml`. Fill in the blanks:

```dockerfile
FROM ______
WORKDIR /work
COPY . .
CMD ["cargo", "______"]
```

- `FROM` names the image to start from (the one you used above).
- `WORKDIR` is the folder inside the container where we work.
- `COPY . .` copies your project into the container. This time we copy it in, instead of sharing the folder.
- `CMD` is the command that runs when the container starts.

Also make a file named `.dockerignore` with the lines `target/` and `.git/`, so that we do not copy build output or history into the container. Then build and run it:

```bash
docker build -t cs173-tests .
docker run --rm cs173-tests
echo $?
```

`docker build` makes an *image* from your recipe, and `-t` names it. When you are done, remove the image to give back the disk space: `docker rmi cs173-tests`. **In your README, say what the difference is between sharing a folder with `-v` and copying it in with `COPY`.**

### Part 5: Do It for Python (goal only)

Your goal: test a small Python function inside a throwaway container.

1. Make a folder `py_tests` in your repository.
2. Write `fizz_buzz.py` with the function `fizz_buzz(n)` from the Unit Testing lab, in Python. It returns `"FizzBuzz"`, `"Fizz"`, `"Buzz"`, or the number as text.
3. Write `test_fizz_buzz.py` with tests (functions whose names start with `test_`, using plain `assert`) for a normal number, a multiple of 3, a multiple of 5, and `15`.
4. Run the tests in a `python:3.12-slim` container, without installing anything on your computer. The pytest tool is not part of the image, so install it inside the container before you run it.
5. Break one test on purpose and record the exit code.

Hints: the shape of the command is the same as in Part 3, with a different image. To run two commands in one container, give it a shell: `sh -c "first command; second command"`. The command that installs pytest is `pip install -q pytest`, and the command that runs it is `python -m pytest -q`. Write down the full command that works, in your README.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain:

- the `unit_testing_sample` project with its tests
- a `Dockerfile` and a `.dockerignore` for it
- the `py_tests` folder with `fizz_buzz.py` and `test_fizz_buzz.py`
- a `README.md` with the exact `docker` commands you ran, and your answers to the bolded questions on this page

## How It Is Graded

The rubric below counts your container runs, your explanations, your Python tests, and your submission.

## Self-Check

- [ ] `docker ps -a` shows no leftover containers from this lab.
- [ ] Your README has the commands for both the Rust and the Python runs, and each one uses `--rm`.
- [ ] You saw a non-zero exit code from a deliberately failing test, and restored the test.
- [ ] You removed the `cs173-tests` image with `docker rmi`.
- [ ] `git status` is clean, and no `target/` or `__pycache__/` folder is committed.
