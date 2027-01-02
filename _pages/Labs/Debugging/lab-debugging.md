---
layout: assignment
permalink: /Labs/Debugging
title: "CS173: Intro to Computer Science - Debugging a Program"

info:
  coursenum: CS173
  points: 100
  purpose: "To find and fix bugs with a method (guess, then evidence), using dbg!, panics, and a debugger, and to keep a log of how you found them."
  goals:
    - To use the debugger to identify code bugs
    - To read compiler errors and runtime panics
    - To check a guess with evidence before changing code
  rubric:
    - weight: 10
      description: "Bug 1: slope (Reproduced and Located)"
      preemerging: The bug is not described
      beginning: The wrong output is shown but not the expected one
      progressing: The wrong and expected outputs are shown, with the cause stated loosely
      proficient: The wrong output (0), the expected output (about 0.33), and the exact line and expression that caused it are recorded
    - weight: 10
      description: "Bug 1: Evidence From dbg! and the Debugger"
      preemerging: No evidence of looking is given
      beginning: Only dbg! or only gdb output is shown
      progressing: Both are used, but the output is not explained
      proficient: The dbg! output and a gdb session (break, print, next) are recorded, and each value is explained
    - weight: 10
      description: "Bug 1: Fix and Why It Works"
      preemerging: The program still prints 0
      beginning: The program is changed but still prints a wrong value
      progressing: The program prints about 0.3333, but the reason is not given
      proficient: The program prints about 0.3333 using decimal division, and the log says why whole-number division gave 0
    - weight: 10
      description: "Bug 2: Celsius to Fahrenheit"
      preemerging: The bug is not found
      beginning: The guess is wrong or missing
      progressing: The bug is found, but the guess was written after the fix
      proficient: The guess was written first, checked with evidence, and the program prints 104 F for 40 C
    - weight: 10
      description: "Bug 3: seats_left"
      preemerging: The panic is not read
      beginning: The panic is read but the fix removes the check by wrapping silently
      progressing: The function handles too many students, with a gap in the explanation
      proficient: The panic message and backtrace were read, and the function now returns the right thing (using checked_sub or saturating_sub, by your decision) with the decision explained
    - weight: 10
      description: Debugging Log Quality
      preemerging: There is no DEBUGGING.md
      beginning: The log lists fixes only
      progressing: The log has guess, evidence, and fix for each bug, with one missing
      proficient: DEBUGGING.md has, for each bug, a guess, the evidence, the fix, and one sentence on why the fix works
    - weight: 10
      description: Tests for the Fixes
      preemerging: No test exists
      beginning: A test exists but does not fail on the original code
      progressing: Tests exist for two of the three bugs
      proficient: Each fixed function has a test that failed before the fix and passes after, run with cargo test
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
    - rtitle: "Debugging Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-debugging.md"
    - rtitle: "Testing Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-testing.md"
  questions:
    - "What is the difference between a compile error and a runtime error?"
    - "When would you use dbg! and when would you use the debugger?"

tags:
  - debugging

---

## Purpose

A bug is a gap between what you expected and what the program did. Finding it is a skill with a method, and you get better with practice. In this lab, you will find and fix three bugs, and keep a log of how you found each one. The log matters as much as the fix: it shows how you think.

Read the [Debugging walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-debugging.md) first. The lab gives less help as it goes: Bug 1 is walked through, Bug 2 gives you a table to fill in, and Bug 3 is goal-only.

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from a project folder use `run cargo run`.

In your `cs173-labs` repository, make a folder `debugging` with three Cargo projects: `slope`, `celsius`, and `seats`. Start a file `debugging/DEBUGGING.md`, and record each bug as you go with these headings: **What I expected**, **What happened**, **My guess**, **Evidence**, **Fix**, and **Why the fix works**.

### Bug 1: slope (walked through)

1. Make the project: `run cargo new slope`. Type the slope program from the walk-through (the first one, with the comment at the top) into `src/main.rs`, and run `run cargo run`. It prints `The slope is 0`.
2. Write your guess in the log before you look at anything else.
3. Add `dbg!` around `ydiff` and `xdiff`, run it, and put the output in the log. Explain what each value tells you.
4. Run the program in `gdb`: `break src/main.rs:10`, `run`, `print xdiff`, `print ydiff`, `next`, `next`, `print slope`. Paste the session into the log, and explain it.
5. Fix the program so that it prints about `0.3333`. Remove the `dbg!` calls. Commit with a message that says what you fixed.

### Bug 2: Celsius to Fahrenheit (a table to fill in)

Make `run cargo new celsius` and type in the program from the end of the walk-through. For 40 degrees Celsius, the correct answer is 104. Fill in this table in your log:

| Step | Your entry |
|-|-|
| Expected | ____ |
| Actual | ____ |
| My guess (written before checking) | ____ |
| The value of `9 / 5` | ____ (print it) |
| Fix | ____ |

Fix the program, and add a unit test (see the testing walk-through) that checks 40 C is 104 F and 0 C is 32 F. Move the conversion into a function `to_fahrenheit(celsius: f64) -> f64` so that you can test it. Run `run cargo test`.

### Bug 3: seats_left (goal only)

Make `run cargo new seats` and type in the `seats_left` program from the walk-through. It panics with `attempt to subtract with overflow` when more students are enrolled than seats. Your goal: change the function so that it handles that case, without a panic. There is more than one reasonable answer: return `0`, or return an `Option` (`None` when over capacity). Choose one, and explain in your log why. Write tests for a normal case, the exactly-full case, and the over-capacity case.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `debugging/slope`, `debugging/celsius`, `debugging/seats`, and `debugging/DEBUGGING.md`, with no `target/` folders. Answer these questions at the end of your log: What is the difference between a compile error and a runtime error? When would you use `dbg!`, and when would you use the debugger?

## How It Is Graded

The rubric counts each bug (the cause, the evidence, and the fix), your log, your tests, and the submission practices that apply to every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] Each bug has a guess in the log that was written before the fix.
- [ ] `run cargo test` passes in `celsius` and `seats`.
- [ ] The `dbg!` calls are gone from the finished code.
- [ ] `git status` is clean, and no `target/` is committed.
- [ ] You can explain each fix in one sentence.
