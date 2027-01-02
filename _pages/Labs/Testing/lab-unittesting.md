---
layout: assignment
permalink: /Labs/UnitTesting
title: "CS173: Intro to Computer Science - Unit Testing"


info:
  coursenum: CS173
  points: 100
  purpose: "To design unit tests that find bugs, and to run them with cargo test."
  goals:
    - To design unit tests appropriate to a program
    - To implement unit tests in Rust with cargo test
    - To run test cases and interpret the report
    - To design unit tests for good code coverage and boundary input cases
  rubric:
    - weight: 8
      description: string_equals Fixed and Tested
      preemerging: The function is not fixed and has no test
      beginning: The function is fixed but no test failed before the fix
      progressing: The function is fixed and tested with a case that failed first
      proficient: The function is fixed, with tests for same text, different text, and different text of the same length, written before the fix
    - weight: 8
      description: fizz_buzz Fixed and Tested
      preemerging: The function is not fixed and has no test
      beginning: The function is fixed but only one case is tested
      progressing: Most cases are tested (plain, 3, 5), but not 15
      proficient: Plain, multiple of 3, multiple of 5, and multiple of 15 are tested, and the function is fixed
    - weight: 8
      description: total_cost Fixed and Tested
      preemerging: The function is not fixed and has no test
      beginning: The function is fixed but tests use == on decimals
      progressing: Taxable and non-taxable cases are tested with a tolerance, with one gap
      proficient: Taxable and non-taxable cases are tested with a tolerance, and the function is fixed
    - weight: 8
      description: is_acute Fixed and Tested
      preemerging: The function is not fixed and has no test
      beginning: The function is fixed but only an easy case is tested
      progressing: Acute, obtuse, and invalid triangles are tested, but not the right-triangle boundary
      proficient: Equilateral, right (3-4-5), obtuse, and invalid triangles are tested, and the function is fixed
    - weight: 10
      description: Boundary and Edge Cases
      preemerging: No boundary case is tested
      beginning: One boundary case is tested without saying why it is one
      progressing: Boundary cases are tested for most functions
      proficient: A boundary or edge case is tested for every function and the README says why it is one
    - weight: 8
      description: Tests Run With cargo test
      preemerging: Tests do not compile
      beginning: Tests compile but some fail
      progressing: All tests pass, with a minor issue such as an unnamed or duplicated test
      proficient: All tests pass under cargo test, and each test has a name that says what it checks
    - weight: 15
      description: README Questions
      preemerging: The README does not answer the bolded questions
      beginning: One or two are answered
      progressing: Most are answered
      proficient: Every bolded question is answered with a reason
    - weight: 5
      description: Fix Order (Red First)
      preemerging: No evidence a test failed before its fix
      beginning: The README says the tests were written first, with no evidence
      progressing: Git history shows tests before fixes for some functions
      proficient: Git history shows a commit with the failing test before the commit with the fix, for every function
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
tags:
  - testing
  
---

## Purpose

Coming up with test cases is an important part of software engineering that, when done properly, saves everyone a headache. A testing framework lets you write a whole battery of tests that run every time the code changes, so you do not have to type the inputs by hand again. In this lab, you will use Rust's built-in test framework, `cargo test`, to find bugs in code you did not write \[[^1]\].

Read the [Testing walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-testing.md) first. It shows how to write a test and how to read a failure.

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from the `unit_testing_sample` folder use `run cargo test`.

Download the [starter project](../files/lab-unittesting/UnitTestingSampleRust.zip), unzip it, and put the `unit_testing_sample` folder in your `cs173-labs` repository. It contains `src/lib.rs`, which holds four functions. Read the comment above each function carefully to understand what it is supposed to do. **Each function has a bug.** You may find some by reading the code, but it is often easier to write a test that exposes a case where the function gives the wrong answer. Then fix the function, and watch your test turn green. Run your tests from inside the project folder with:

```bash
run cargo test
```

This lab gives you less help as it goes: the first function is walked through in full, the second has blanks, and the last two are yours.

### 1. string_equals (walked through)

`string_equals(a, b)` should return `true` if the text in `a` is the same as the text in `b`. Add this test module to the bottom of `src/lib.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_equals_same_text() {
        assert!(string_equals("Ursinus", "Ursinus"));
    }

    #[test]
    fn string_equals_different_text_same_length() {
        assert!(!string_equals("abc", "abd"));
    }
}
```

Run `run cargo test`. One test passes and one fails. Why does a function that only compares the lengths of the two strings pass the first test? **In your README, explain what the failing test told you about the bug.** Fix `string_equals`, and run the tests again.

### 2. fizz_buzz (blanks)

`fizz_buzz(n)` returns `"Fizz"` if `n` is divisible by 3, `"Buzz"` if it is divisible by 5, `"FizzBuzz"` if it is divisible by both, and the number as text otherwise. Add these to your `tests` module and fill in the blanks. Pick inputs for each case:

```rust
    #[test]
    fn fizz_buzz_plain_number() {
        assert_eq!(fizz_buzz(7), "7");
    }

    #[test]
    fn fizz_buzz_three() {
        assert_eq!(fizz_buzz(____), "Fizz");
    }

    #[test]
    fn fizz_buzz_five() {
        assert_eq!(fizz_buzz(____), "Buzz");
    }

    #[test]
    fn fizz_buzz_both() {
        assert_eq!(fizz_buzz(____), "____");
    }
```

**Which test fails, and which input is it testing?** Fix the function.

### 3. total_cost

Write the tests yourself, with no skeleton. `total_cost(price, tax, taxable)` returns the price plus the tax if the item is taxable, and the price alone if it is not. Remember that you cannot compare decimal numbers with `assert_eq!` and expect them to match exactly: check that the difference is smaller than a tolerance, such as `(result - expected).abs() < 1e-9`. Write at least one test for a taxable item and one for an item that is not taxable. Fix the function.

### 4. is_acute

Write the tests yourself. A triangle is acute if the sum of the squares of its two shorter sides is greater than the square of the longest side. It is only a valid triangle if the sum of the two shorter sides is greater than the longest side. Think about which inputs matter: an equilateral triangle, a right triangle such as 3, 4, 5 (which is **not** acute), an obtuse triangle, and a set of three lengths that cannot form a triangle at all. **Which of your tests is a boundary case, and why?** Fix the function.

## Extra Credit (10%): New Code Samples

Do you have a function that you wrote that has a bug that is hard to find? In your README, include the function and a description of the bug, and we might share it (anonymously) in this lab for others to explore.

## What to Turn In

Commit your work and push it to your `cs173-labs` repository. Your repository must contain the `unit_testing_sample` folder, with your tests and your fixed functions, and a `README.md` that answers every bolded question on this page and describes what you did. Use `cargo fmt` to format your code, and add `///` comments to your functions. Submit the address of your repository. **All of your tests must pass when your grader runs `cargo test`.**

## How It Is Graded

The rubric below counts the fixed functions, the quality of your test cases (including boundaries), your formatting and documentation, and your writeup.

## Self-Check

- [ ] `run cargo test` reports every test passing.
- [ ] Each function has at least two tests, and at least one is a boundary or edge case.
- [ ] You wrote each test before you fixed the function it tests, and you saw it fail first.
- [ ] `git status` is clean and `git log --oneline` shows commits for each function.
- [ ] Your README answers every bolded question.

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/) and [Prof. Ann Marie Schilling](https://web.archive.org/web/20220815213157/https://www.ursinus.edu/live/profiles/133-ann-marie-v-schilling), and adapted from a Java version.
