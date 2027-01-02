---
layout: assignment
permalink: /Labs/AverageFunction
title: "CS173: Intro to Computer Science - Averaging Functions"

info:
  coursenum: CS173
  points: 100
  purpose: "To remove repeated code by writing functions with parameters and return values, and to merge two similar functions into one."
  goals:
    - To develop functions to abstract program concepts
    - To pass arguments and return values
    - To document and test a function
  rubric:
    - weight: 10
      description: Program Without Functions (Starting Point)
      preemerging: The program does not compute averages
      beginning: Only an equal average is computed
      progressing: Equal and weighted averages are computed by copied code, with one error
      proficient: Assignment and lab averages and the 60/40 weighted course grade are computed correctly with copied code, as the first commit
    - weight: 15
      description: compute_equal_average
      preemerging: The function does not exist
      beginning: The function exists but is wrong, or is not used
      progressing: The function is correct, but is not used for every equal average
      proficient: compute_equal_average(grade1, grade2, grade3) is correct, converts grades to decimals first (no whole-number division), and replaces every copied equal average
    - weight: 15
      description: compute_weighted_average
      preemerging: The function does not exist
      beginning: The function exists but is wrong
      progressing: The function is correct, but the weights are not checked against the example
      proficient: compute_weighted_average takes grades and weights, and gives 86 for the lab's worked example (0.4 times 80 plus 0.6 times 90)
    - weight: 15
      description: Merged compute_average
      preemerging: The function was not merged
      beginning: The merged function exists, but two functions remain with the same code
      progressing: One call site still uses the old functions
      proficient: One six-parameter function computes both the equal and the weighted averages (equal weights are all the same), and the earlier two functions are gone
    - weight: 5
      description: Padding Parameters (Fewer Than Three Grades)
      preemerging: Not handled
      beginning: The README says it is a risk
      progressing: Zero-weight padding is used, with one wrong case
      proficient: A zero grade with a zero weight is used for the missing third value, and the result is correct
    - weight: 5
      description: Doc Comments
      preemerging: No function has a doc comment
      beginning: Some functions have a comment that restates the name
      progressing: Every function has a doc comment, but they omit parameters or the return value
      proficient: Every function has a /// comment that says what it does, what each parameter means, and what it returns
    - weight: 5
      description: Tests
      preemerging: No tests exist
      beginning: One test exists
      progressing: Tests cover each function, with a gap in tolerances
      proficient: Each function has a test with a tolerance for decimals, including the examples from this page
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
    - rtitle: "Functions Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-functions.md"
  questions:
    - "Why did you convert grades to decimals before averaging?"
    - "What weights make the weighted average an equal average?"
    - "What changed when you merged the two functions into one?"

tags:
  - functions

---

## Purpose

Copying and pasting code is tedious, and it multiplies your mistakes: fix a bug in one copy, and it stays in the others. A *function* lets you write the code once and use it many times. In this lab, you will write a program that computes a course grade, and then use functions to shorten it.

Read the [Functions walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-functions.md) first. This lab gives less help as it goes: the first function is given in full, the second has blanks, and the last is goal-only.

## Background

Consider the [grading table of our course syllabus](../#grading). It lists a weight for each part of the course. To compute your course grade, you first average your grades within each part, and then average those averages, with weights. To compute the average of `n` scores, add them up and divide by `n`:

<span>\\(\mu_{x} = \frac{\sum\limits_{i=1}^{n} x_{i}}{n}\\)</span>

For example, grades of 100, 75, and 80 average to 85. A *weighted* average multiplies each value by a weight `w`, where the weights add up to 1:

<span>\\(\mu_{x} = \sum\limits_{i=1}^{n} w_{i} x_{i}\\)</span>

If assignments are 40% of the grade and labs are 60%, and your assignment average is 80 and your lab average is 90, the grade is `0.4 * 0.8 + 0.6 * 0.9 = 0.86`, or 86%. An equal average is the special case where every weight is `1 / n`.

**Convert each grade to a decimal by dividing by `100.0`, so that you never divide whole numbers by accident, and multiply by `100.0` again before you return the result.**

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from a project folder use `run cargo run`.

In your `cs173-labs` repository, make `run cargo new grades` inside a folder `functions`.

### Step 1: The Program Without Functions

In `main`, make variables for three assignment grades and three lab grades (made-up values are fine). Compute the average assignment grade, the average lab grade, and the weighted course grade (60% assignments, 40% labs), with the code copied for each. Print all three. Commit it. This is your starting point, and you will see how tedious it is.

### Step 2: An Equal Average (given in full)

Write this function above `main`, and replace your two copied equal averages with calls to it:

```rust
/// Return the equally weighted average of three grades, each from 0 to 100.
fn compute_equal_average(grade1: f64, grade2: f64, grade3: f64) -> f64 {
    (grade1 / 100.0 + grade2 / 100.0 + grade3 / 100.0) / 3.0 * 100.0
}
```

### Step 3: A Weighted Average (blanks)

Fill in the blanks, and use it for your 60/40 course grade:

```rust
/// Return the weighted average of three grades, given a weight for each.
/// The weights should add up to 1.
fn compute_weighted_average(
    grade1: f64, weight1: f64,
    grade2: f64, weight2: f64,
    grade3: f64, weight3: f64,
) -> f64 {
    (grade1 / 100.0 * ______ + grade2 / 100.0 * ______ + ______) * ______
}
```

Check it against the example above: `compute_weighted_average(80.0, 0.4, 90.0, 0.6, 0.0, 0.0)` is `86`.

### Step 4: Merge Them (goal only)

The two functions are nearly the same algorithm. Your goal: have **one** function, `compute_average`, with six parameters (three grades and three weights), that does both jobs, and delete the other two. What weights give an equal average? Replace every call. If you only have two grades to average, pass `0.0` for the third grade and its weight.

### Step 5: Doc Comments and Tests

Every function gets a `///` comment that says what it does, what each parameter means, and what it returns. Write tests for the examples on this page, comparing decimals with a tolerance (`(a - b).abs() < 1e-9`).

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `functions/grades` (with its tests) and a `functions/README.md` that answers the questions below and says how to run the program. No `target/` folder. Your commit history should show the program before functions (Step 1), and after each function.

## How It Is Graded

The rubric counts each function, your doc comments and tests, and the submission practices that apply to every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `run cargo test` passes, and `run cargo run` prints the same course grade as Step 1.
- [ ] No grade is divided as a whole number.
- [ ] Only `compute_average` is left, and it is called for every average.
- [ ] Every function has a doc comment.
- [ ] `git status` is clean, and no `target/` is committed.
