---
layout: assignment
permalink: /Labs/FinancialAidCalculator
title: "CS173: Intro to Computer Science - Financial Aid Calculator"

info:
  coursenum: CS173
  points: 100
  purpose: "To write a function from a set of rules with conditionals, and to test it at its boundaries."
  goals:
    - To implement conditional rules in a function
    - To read and parse user input
    - To identify and implement appropriate unit test cases, including boundary cases
  rubric:
    - weight: 10
      description: Reading Input
      preemerging: The program reads no input
      beginning: Input is read but not trimmed or parsed
      progressing: Income and children are parsed, with no handling of bad input
      proficient: Income and the number of children are read and parsed, and non-numbers get a message instead of a panic
    - weight: 10
      description: financial_aid is a Function
      preemerging: All logic is in main
      beginning: The function exists but also prints or reads input
      progressing: The function is separate, with an awkward signature
      proficient: financial_aid(income, children) is a function that takes values and returns the dollars, and main only reads and prints
    - weight: 10
      description: Income Over $40,000
      preemerging: Wrong amount
      beginning: Correct for some incomes over 40,000, with the boundary wrong
      progressing: Correct, with 40,000 handled wrong
      proficient: Incomes above 40,000 get 0, and exactly 40,000 gets the 30,000 to 40,000 rules
    - weight: 10
      description: Income $30,000 to $40,000
      preemerging: Wrong amount
      beginning: One of the child counts is right
      progressing: Both are right, with a boundary wrong
      proficient: 3 or more children get $1,000 each and 2 or fewer get $500 each, and exactly 30,000 and 40,000 are in this band
    - weight: 10
      description: Income $20,000 to $30,000
      preemerging: Wrong amount
      beginning: One case is right
      progressing: Two cases are right, with a gap
      proficient: 2 or more children get $1,500 each, exactly 1 child gets $2,000 total, 0 children get 0, and exactly 20,000 is in this band while 30,000 is not
    - weight: 5
      description: Income Under $20,000 and Bad Counts
      preemerging: Wrong amount
      beginning: The rate is right but negative children give negative aid
      progressing: Both are right, with a gap
      proficient: Under 20,000 gets $2,100 per child, and a negative number of children gives 0
    - weight: 15
      description: "Unit Tests: Boundaries"
      preemerging: No tests exist
      beginning: Tests exist for the easy middle values only
      progressing: Tests cover most bands, but some boundaries are missing
      proficient: Tests cover every band and both sides of every boundary (19,999.99 and 20,000; 29,999.99 and 30,000; 40,000 and 40,000.01), and each name says what it tests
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
    - rtitle: "Booleans and Conditionals Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-conditionals.md"
    - rtitle: "Testing Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-testing.md"
  questions:
    - "Which inputs are boundaries, and why did you test both sides of each?"

tags:
  - testing
  - conditionals

---

## Purpose

A program that decides something by rules is easy to get subtly wrong at the edges. In this lab \[[^1]\], you will write a function that applies a set of rules with `if` and `else if`, and a set of unit tests that check it, especially at the boundaries between rules.

Read the [Booleans and Conditionals walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-conditionals.md) and the [Testing walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-testing.md) first.

## Background

A non-governmental organization has a large donation to help families in need, and needs a program to calculate the amount of financial assistance for each family. The amount depends on the annual household income and the number of children:

- If the annual household income is greater than $40,000, no aid is provided.
- If the income is between $30,000 (inclusive) and $40,000 (inclusive):
    - With three or more children, provide $1,000 per child.
    - With two or fewer children, provide $500 per child.
- If the income is from $20,000 (inclusive) to $30,000 (not inclusive):
    - With at least two children, provide $1,500 per child.
    - With exactly one child (use `==` for this), provide $2,000 total.
    - With no children, no aid is provided.
- If the income is less than $20,000, provide $2,100 per child.

Numbers in Rust have no commas, so write `40000.0`. If someone reports a negative number of children, do not return negative aid: return `0`.

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from a project folder use `run cargo run`.

In your `cs173-labs` repository, make `run cargo new aid` inside a folder `testing`. This lab gives less help as it goes.

### Part 1: The Function (signature given)

Write the rules as a function (a `///` comment, and the signature below, are given):

```rust
/// Return the dollars of aid for a household with the given annual income and number of children.
fn financial_aid(income: f64, children: i32) -> f64 {
    // your if / else if / else chain goes here
}
```

Order the checks so that each boundary lands in the right band. Nested `if` statements inside a band are fine.

### Part 2: Tests First (one given, the rest goal-only)

Before you finish the function, write the tests. Here is one, given in full, for the top band:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn income_just_over_forty_thousand_gets_nothing() {
        assert_eq!(financial_aid(40000.01, 3), 0.0);
    }
}
```

Your goal: write tests so that **every band, and both sides of every boundary**, has a test. A boundary is where the answer changes, like 19,999.99 and 20,000. Also test one child, no children, and a negative number of children. Run `run cargo test` and watch the tests that you expect to fail, fail, before you make them pass.

### Part 3: Reading Input (goal only)

In `main`, read the income and the number of children from the user (see the walk-through for `read_line`, `trim`, and `parse`), call `financial_aid`, and print the result. If either value is not a number, print a message and stop; do not panic.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `testing/aid` (with its tests) and a `testing/README.md` that lists your tests in a table (input, expected answer, and why you chose it) and says how to run the program. No `target/` folder.

## How It Is Graded

The rubric counts each band of the rules, your input handling, and the quality of your tests, and the submission practices that apply to every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `run cargo test` passes, and each test name says what it checks.
- [ ] Both sides of 20,000, 30,000, and 40,000 are tested.
- [ ] A negative number of children gives 0, and typing `abc` does not panic.
- [ ] `git status` is clean, and no `target/` is committed.

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/) and adapted from a Java version.
