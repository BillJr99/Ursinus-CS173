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
    - weight: 12
      description: "A JUnit test class tests the functions in the sample project"
      preemerging: "No test class is submitted"
      beginning: "A test class exists but has the default fail line still in it or tests only one function"
      progressing: "Tests exist for most functions but one function has none"
      proficient: "A JUnit test class has at least one @Test per function in UnitTestingSample, with the default fail line removed"
    - weight: 10
      description: "String equality test uses new String"
      preemerging: "No String equality test exists"
      beginning: "The test uses string literals so == seems to pass"
      progressing: "The test uses new String but covers only one case"
      proficient: "The String equality tests create values with new String and check both equal and not-equal pairs"
    - weight: 12
      description: "README lists planned test cases and the failure each exposes"
      preemerging: "The README has no test plan"
      beginning: "The README lists tests with no description of the failure each one exposes"
      progressing: "The README lists tests and failures for most functions"
      proficient: "For each function, the README lists the test cases planned and what failure each one is looking to expose"
    - weight: 10
      description: "Boundary cases and floating point tolerance"
      preemerging: "Tests only check one typical input"
      beginning: "Tests include one edge case"
      progressing: "Tests include several edge cases but floating point comparisons use no tolerance"
      proficient: "Tests include typical and boundary inputs for each function, and floating point results use the third assertEquals tolerance parameter"
    - weight: 11
      description: "Tests expose each bug"
      preemerging: "No test fails on the original code"
      beginning: "Tests fail for fewer than half of the bugs"
      progressing: "Tests fail for most bugs but miss one"
      proficient: "Each function's bug is exposed by at least one test that fails on the original code and passes after the fix"
    - weight: 14
      description: "Bugs are found and fixed"
      preemerging: "No bugs are fixed"
      beginning: "Fewer than half of the bugs are fixed"
      progressing: "Most bugs are fixed but one remains or a fix breaks another case"
      proficient: "Every function's bug is identified, and the code is fixed so the function does what its documentation says"
    - weight: 6
      description: "All tests pass"
      preemerging: "Most tests fail or the project does not run"
      beginning: "Several tests fail"
      progressing: "One test fails"
      proficient: "All tests pass when run"
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted 6 or more days after the due date (after the 10 day window closed), or never submitted"
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)"
      progressing: "Submitted 1 to 2 days after the due date (10 to 20 percent late penalty)"
      proficient: "Submitted on or before the due date and time"
    - weight: 3
      description: "Submission logistics"
      preemerging: "The submission is in the wrong place or format (for example, a project folder, a screenshot, or a link instead of an exported ZIP) and cannot be opened"
      beginning: "The submission is in the right place but is not the exported project ZIP, or more than one conflicting submission was made"
      progressing: "The exported project ZIP was submitted once in the right place, with one minor issue (for example, it was exported before the README was saved, or the ZIP has a different name than the project)"
      proficient: "One exported project ZIP was submitted in the right place, it opens without errors, and it contains the saved README"
    - weight: 4
      description: "All required files included"
      preemerging: "Two or more required files are missing (for example, no README and no source file)"
      beginning: "One required file is missing, or a file is present but empty or does not open; expected: the exported project ZIP, the fixed project source, the JUnit test class and the saved README with the test plan"
      progressing: "Every required file is present and opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the fixed project source, the JUnit test class and the saved README with the test plan"
      proficient: "Every required file is present, complete and opens; expected: the exported project ZIP, the fixed project source, the JUnit test class and the saved README with the test plan"
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "The ZIP is mostly extra material (build output, compiled files, or several old copies of the project)"
      beginning: "The ZIP contains a large amount of extra material (for example, a build or dist folder, or several copies of the project)"
      progressing: "The ZIP contains one or two stray items (for example, a compiled .class file, IDE settings folder, or OS file such as .DS_Store)"
      proficient: "The ZIP contains only the project source, the assignment files and the README, with no build output, compiled files, IDE or OS junk, or duplicate copies"
    - weight: 3
      description: "Organization and formatting"
      preemerging: "Code is not indented or spaced consistently, and the project layout is hard to follow"
      beginning: "Indentation or spacing is inconsistent in several places, or the code is not in a logical order"
      progressing: "Indentation and spacing are consistent with a few isolated slips, and the project layout is logical"
      proficient: "Indentation and spacing are consistent throughout, blocks are in a logical order, and the project layout is clear"
    - weight: 3
      description: "Naming"
      preemerging: "Most names do not follow the course Style Guide (for example, single-letter variable names, or names that do not describe what they hold)"
      beginning: "Several names break the Style Guide, or required names given on this page are not used; test functions are named for the function they test (for example, testFizzBuzz)"
      progressing: "Names follow the Style Guide and the required names from this page, with one or two exceptions"
      proficient: "Every class, function and variable name follows the Style Guide (camelCase, descriptive), and every name this page requires is spelled exactly as given; test functions are named for the function they test (for example, testFizzBuzz)"
    - weight: 5
      description: "Documentation"
      preemerging: "There is no README and no comments or Javadoc"
      beginning: "A README or comments are present but thin: the README does not say how to run the program, or comments only restate the code"
      progressing: "The README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "The README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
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
