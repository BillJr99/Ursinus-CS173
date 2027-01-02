---
layout: assignment
permalink: /Labs/DockerTesting
title: "CS173: Intro to Computer Science - Testing in a Container"

info:
  coursenum: CS173
  points: 100
  purpose: "To run your tests inside the course container, and to write a Dockerfile that builds and runs them."
  goals:
    - To explain what a container is and why a test result should not depend on one machine
    - To run cargo test and pytest inside the course container
    - To write a small Dockerfile that builds and runs a project's tests
  rubric:
    - weight: 5
      description: Docker Works (Lab 2 proof)
      preemerging: The Container proof is missing
      beginning: Only one of docker --version and the hello-world run is pasted
      progressing: Both are pasted, with a minor error
      proficient: The README's Container proof has docker --version and the hello-world run, both with --rm
    - weight: 10
      description: Isolation Explained (Lab 2 proof)
      preemerging: The README does not explain the isolation demo
      beginning: The README says the file vanished, without saying what is shared
      progressing: The README explains what is shared, with one error
      proficient: The README explains what a container can and cannot change on your computer, using Lab 2's demo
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
    - rtitle: "Lab 2: Running Your Projects in a Container"
      rlink: "Labs/Containers"
    - rtitle: "Docker: Get Started"
      rlink: "https://docs.docker.com/get-started/"

tags:
  - testing
  - docker

---

## Purpose

"It works on my machine" is the most expensive sentence in software. A test that passes for you and fails for someone else is not telling you much, and the usual cause is a difference between the two machines: a different version of a compiler, a leftover file, a setting you forgot you changed. A *container* fixes this. It is a small, clean Linux system that starts from a known recipe, runs your program, and is thrown away when it finishes.

[Lab 2](Containers) installed Docker and built the course image `cs173`. This lab uses that image to run your tests, and adds the parts Lab 2 did not cover: exit codes, writing a `Dockerfile`, `.dockerignore`, sharing a folder against copying it, and `pytest`.

You will need the `unit_testing_sample` project from the [Unit Testing lab](UnitTesting), with its tests, in your `cs173-labs` repository.

## What to Do

### Part 1: Docker Works (reminder)

Lab 2 already installed Docker and ran `hello-world`. If you skipped it, do [Lab 2](Containers) first. Then run:

```bash
docker --version
docker run --rm hello-world
```

**What you should see:** a version line, then `Hello from Docker!`. Paste both in your README.

### Part 2: Isolation (reminder)

Lab 2 wrote a file into the shared folder and installed a package into the container, then showed that the file survived and the package did not. Run the same demo again if you need to, then **in your README, explain what a container can and cannot change on your computer.**

### Part 3: Run Your Tests in the Container (reminder)

Go to the folder that holds your `unit_testing_sample` project (the one with `Cargo.toml`), and run the tests in the course container:

```bash
run cargo test
```

The `run` script from Lab 2 shares the current folder at `/work` and starts there, so the command is the same as:

```bash
docker run --rm -v "$PWD":/work -w /work cs173 cargo test
```

Read the flags one more time:

| Piece | What it does |
|-|-|
| `docker run --rm` | Start a container, and delete it when it ends. |
| `-v "$PWD":/work` | Share your current folder with the container as `/work`. This is the one thing the container can see of your computer. |
| `-w /work` | Start in that folder. |
| `cs173` | The course image: a Linux system with Rust, Python, pytest, rustfmt, clippy, gdb and vim. |
| `cargo test` | The command to run inside. |

The first run starts in a moment. Check the result with `echo $?`. A `0` means the tests passed. Anything else means that something failed, which is how a computer, rather than a person, reads the answer. **In your README, give the command that you ran, and explain why the exit code matters.**

Now break something on purpose: change one expected value in a test, run the command again, and look at `echo $?`. Put the test back.

### Part 4: Write a Dockerfile (blanks)

Typing that long command is tedious, so we write the recipe down in a file named `Dockerfile` in the same folder as `Cargo.toml`. Fill in the blanks:

```dockerfile
FROM ______
WORKDIR /work
COPY . .
CMD ["cargo", "______"]
```

- `FROM` names the image to start from. Use `cs173`, the course image from Lab 2.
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

Your goal: test a small Python function inside the course container.

1. Make a folder `py_tests` in your repository.
2. Write `fizz_buzz.py` with the function `fizz_buzz(n)` from the Unit Testing lab, in Python. It returns `"FizzBuzz"`, `"Fizz"`, `"Buzz"`, or the number as text.
3. Write `test_fizz_buzz.py` with tests (functions whose names start with `test_`, using plain `assert`) for a normal number, a multiple of 3, a multiple of 5, and `15`.
4. Run the tests in the `cs173` container. The image already has `pytest`, so you do not install anything:

```bash
run python3 -m pytest -q
```

5. Break one test on purpose and record the exit code.

Write down the full command that works, in your README.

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
