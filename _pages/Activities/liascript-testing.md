<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-testing.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->

# Testing in Rust with cargo test

Code that looks right and code that is right are different things. A *test* is a small program that calls your code with an input you chose and checks that the answer is the one you expected. This walk-through shows you how to write tests in Rust, how to choose inputs worth testing, and how to run them with one command.

**What you will be able to do**

- Write a unit test with `#[test]` and `assert_eq!`.
- Run tests with `cargo test` and read a failure.
- Choose inputs that are likely to expose a bug: normal cases, boundaries, and invalid input.
- Compare decimal numbers with a tolerance.
- Test that a function stops (panics) when it should.

> Every program on this page was compiled and run in the course container before it was published, so the output shown is what you should get. [Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers) builds that container.

# Part 1: A Function That Looks Fine

## Discuss

Here is a function that finds the area of a triangle. Read it. Is it right? Do not run it yet; decide first, then compare with your neighbor.

```rust
fn triangle_area(base: i32, height: i32) -> i32 {
    1 / 2 * base * height
}

fn main() {
    println!("{}", triangle_area(5, 2));
    println!("{}", triangle_area(3, -2));
}
```

What do you expect it to print for a base of 5 and a height of 2?

## Do

Make a project with `run cargo new area` from your repository root, put this in `src/main.rs`, and run it from the `area` folder with `run cargo run`.

```
0
0
```

Both answers are zero. The compiler is happy, and the program runs, and the answer is wrong. In Rust, `1 / 2` is whole-number division, which is `0`. That is why we test: the compiler checks that your code is *well formed*, and only a test checks that it is *correct*.

The second call is a different kind of question. What should the area of a triangle with a negative height be? There is no single right answer; the point is to notice that you have to decide, and to write the decision down as a test.

# Part 2: Your First Test

## Discuss

A good test states what the answer should be before the code produces it. If the triangle has a base of 5 and a height of 2, the area is 5. What number goes on the right side of a test that checks this?

## Do

Add this to the bottom of `src/main.rs`. This one is given in full:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_by_two() {
        assert_eq!(triangle_area(5, 2), 5);
    }
}
```

- `#[cfg(test)]` means "only build this when testing."
- `use super::*;` brings the functions from above into the test module.
- `#[test]` marks a function as a test.
- `assert_eq!(actual, expected)` checks that the two are equal, and stops the test with a message if they are not.

Run `run cargo test`:

```
running 1 test
test tests::five_by_two ... FAILED

failures:

---- tests::five_by_two stdout ----

thread 'tests::five_by_two' (102) panicked at src/main.rs:16:9:
assertion `left == right` failed
  left: 0
 right: 5
```

The number in parentheses and the line number may differ on your machine. Read the message from the bottom. `left` is what your function returned (0) and `right` is what the test expected (5). The test points at the line to look at. Now fix `triangle_area` so that it multiplies first, `base * height / 2`, and run `run cargo test` again. It passes.

Which side of the failure message is the value your function returned?

[(X)] `left`
[( )] `right`

# Part 3: Choosing Inputs

## Discuss

One passing test does not mean the function is right; it means the function is right for that one input. How many tests would convince you? Which inputs would you pick? Write your list before you read on.

## Do

Here is a function, and a test with a blank for you to fill in. Fill in the blank with a score that sits exactly on a boundary.

```rust
fn letter_grade(score: u32) -> char {
    if score >= 90 {
        'A'
    } else if score >= 80 {
        'B'
    } else {
        'F'
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_of_an_a() {
        assert_eq!(letter_grade(95), 'A');
    }

    #[test]
    fn exactly_ninety() {
        assert_eq!(letter_grade(____), 'A');
    }

    #[test]
    fn just_below_ninety() {
        assert_eq!(letter_grade(____), 'B');
    }
}
```

A bug is most likely at a *boundary*, where the answer changes. The values to test are the boundary itself (90), the value just below it (89), and a value well inside each range. These are the ones that catch `>` written where `>=` was meant.

Which input is the most useful for catching a `>` that should have been `>=`?

[( )] 95
[(X)] 90
[( )] 100

Now write your own tests, with no skeleton: add a test for a score of `0`, for a score of `80`, and for a score of `79`. Does the function give the answer you would choose? There is no `C` or `D` in this function. Is that a bug? If you think it is, write the failing test first, and then fix the function.

# Part 4: Decimal Numbers and Panics

## Discuss

Try this in your head: is `0.1 + 0.2` equal to `0.3`? Computers store decimal numbers in binary, and many of them cannot be stored exactly. What would a test have to do differently?

## Do

```rust
fn average(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "average of no values");
    values.iter().sum::<f64>() / values.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_are_close_not_equal() {
        assert_ne!(0.1 + 0.2, 0.3);
        assert!((0.1_f64 + 0.2 - 0.3).abs() < 1e-9);
    }

    #[test]
    fn average_of_three() {
        let result = average(&[1.0, 2.0, 6.0]);
        assert!((result - 3.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "average of no values")]
    fn average_of_nothing_panics() {
        average(&[]);
    }
}
```

- To compare decimals, check that the *difference* is smaller than a *tolerance*: `(a - b).abs() < 1e-9`.
- `#[should_panic]` passes only if the code panics. Use it when the right behavior for bad input is to stop.
- `assert!(condition)` checks a true or false value, and `assert_ne!` checks that two values differ.

The tolerance `1e-9` means one billionth. When would you want a larger tolerance?

# Part 5: Running Tests

## Do

| Command | What it does |
|-|-|
| `cargo test` | Runs every test and prints a summary. |
| `cargo test five` | Runs only tests whose name contains `five`. |
| `cargo test -- --nocapture` | Shows what `println!` prints inside tests. |

The exit code of `cargo test` is `0` when everything passes and non-zero when anything fails, which is how other programs, such as GitHub Actions, know whether your code is healthy. Try `echo $?` right after a run.

Tests should be small and each should check one idea, with a name that says which. A test named `five_by_two` tells you what broke before you read the code.

## Where Next?

You now run tests in the course container, so the answer does not depend on whose laptop it is. The container starts clean every time, and it is deleted when it finishes. The next lab writes a `Dockerfile` that builds the same tests into an image, so a computer rather than a person can run them.

Before the next lab, think about it: why might a test pass on your laptop and fail on a classmate's? Write down two reasons, then compare notes with your neighbor.
