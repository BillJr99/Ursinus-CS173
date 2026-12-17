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
    - weight: 40
      description: Algorithm Implementation
      preemerging: The algorithm fails on the test inputs due to major issues, or the program fails to compile and/or run
      beginning: The algorithm fails on the test inputs due to one or more minor issues
      progressing: The algorithm is implemented to solve the problem correctly according to given test inputs, but would fail if executed in a general case due to a minor issue or omission in the algorithm design or implementation
      proficient: A reasonable algorithm is implemented to solve the problem which correctly solves the problem according to the given test inputs, and would be reasonably expected to solve the problem in the general case
    - weight: 20
      description: Test Cases
      preemerging: Testing was performed outside of the unit test framework, or not performed at all
      beginning: Trivial test cases are provided in a unit test framework
      progressing: Test cases that cover some, but not all, boundary cases and branches of the program are provided
      proficient: Test cases that cover all boundary cases and branches of the program are provided
    - weight: 10
      description: Formatting
      preemerging: Code is not formatted with cargo fmt, and spacing is generally inappropriate or inconsistent
      beginning: Code is mostly formatted with cargo fmt, with a few isolated inconsistencies
      progressing: Code is formatted with cargo fmt, with minor adjustments needed
      proficient: Code is formatted with cargo fmt, and spacing is appropriate and consistent
    - weight: 10
      description: Code Quality
      preemerging: Prior code quality feedback and style guide standards are not reflected in the submitted code to a great extent
      beginning: Code quality conforms to several standards in the course Style Guide, and progress is demonstrated in improving code quality from prior feedback
      progressing: Code quality conforms to the Rust style and the standards in the course Style Guide to a great extent, with a few identified areas of improvement
      proficient: Code quality substantially conforms to the Rust style and the standards in the course Style Guide
    - weight: 10
      description: Code Documentation
      preemerging: Code commenting and structure are absent, or code structure departs significantly from best practice
      beginning: Code commenting and structure is limited in ways that reduce the readability of the program; specifically, doc comments (///) are present for some functions
      progressing: Code documentation is present that re-states the explicit code definitions
      proficient: Code is documented at non-trivial points in a manner that enhances the readability of the program; specifically, doc comments (///) are present for all functions
    - weight: 10
      description: Writeup and Submission
      preemerging: An incomplete submission is provided, or the README file submitted is blank
      beginning: The program is submitted, but not according to the directions in one or more ways (for example, because it is lacking a readme writeup or missing answers to written questions)
      progressing: The program is submitted according to the directions with a minor omission or correction needed, including a readme writeup describing the solution and answering nearly all questions posed in the instructions
      proficient: The program is submitted according to the directions, including a readme writeup describing the solution and answering all questions posed in the instructions  

tags:
  - testing
  
---

## Purpose

Coming up with test cases is an important part of software engineering that, when done properly, saves everyone a headache. A testing framework lets you write a whole battery of tests that run every time the code changes, so you do not have to type the inputs by hand again. In this lab, you will use Rust's built-in test framework, `cargo test`, to find bugs in code you did not write \[[^1]\].

Read the [Testing walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-testing.md) first. It shows how to write a test and how to read a failure.

## What to Do

Download the [starter project](../files/lab-unittesting/UnitTestingSampleRust.zip), unzip it, and put the `unit_testing_sample` folder in your `cs173-labs` repository. It contains `src/lib.rs`, which holds four functions. Read the comment above each function carefully to understand what it is supposed to do. **Each function has a bug.** You may find some by reading the code, but it is often easier to write a test that exposes a case where the function gives the wrong answer. Then fix the function, and watch your test turn green. Run your tests from inside the project folder with:

```bash
cargo test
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

Run `cargo test`. One test passes and one fails. Why does a function that only compares the lengths of the two strings pass the first test? **In your README, explain what the failing test told you about the bug.** Fix `string_equals`, and run the tests again.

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

- [ ] `cargo test` reports every test passing.
- [ ] Each function has at least two tests, and at least one is a boundary or edge case.
- [ ] You wrote each test before you fixed the function it tests, and you saw it fail first.
- [ ] `git status` is clean and `git log --oneline` shows commits for each function.
- [ ] Your README answers every bolded question.

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/) and [Prof. Ann Marie Schilling](https://web.archive.org/web/20220815213157/https://www.ursinus.edu/live/profiles/133-ann-marie-v-schilling), and adapted from a Java version.
