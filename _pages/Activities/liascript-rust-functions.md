<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-functions.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Functions in Rust

A *function* is a named piece of code that you can run whenever you like, with different inputs each time. You have already used some: `println!`, `sqrt`, and `main` itself. In this walk-through, you will write your own, and see why programmers split programs into small functions.

**What you will be able to do**

- Write a function with parameters and a return value, and call it.
- Explain what a parameter is, and what an argument is.
- Explain scope: which variables a function can see.
- Document a function with a `///` comment.
- Break a program into functions that each do one thing.

> Every program on this page was compiled and run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: Calling and Defining Functions

## Discuss

Look at the three lines below. What would you change if you wanted to greet ten people? What would you wish you could write instead?

```rust
fn main() {
    println!("Hello, Ada! Welcome to CS173.");
    println!("Hello, Grace! Welcome to CS173.");
    println!("Hello, Alan! Welcome to CS173.");
}
```

## Do

A function removes the repetition. Define it once, and call it with a different name each time:

```rust
fn greet(name: &str) {
    println!("Hello, {}! Welcome to CS173.", name);
}

fn main() {
    greet("Ada");
    greet("Grace");
    greet("Alan");
}
```

```
Hello, Ada! Welcome to CS173.
Hello, Grace! Welcome to CS173.
Hello, Alan! Welcome to CS173.
```

- `fn greet(name: &str) { ... }` defines a function named `greet`. Its *parameter* `name` is a variable that holds whatever the caller passes in. You must give a type for every parameter.
- `greet("Ada")` *calls* the function. The value `"Ada"` is the *argument*.
- Functions can be defined above or below `main`.

What is the difference between a parameter and an argument?

[( )] They are the same thing
[(X)] A parameter is the variable in the definition; an argument is the value passed in a call

# Part 2: Returning a Value

## Discuss

`greet` prints, but it does not give anything back. Think about `16.0_f64.sqrt()`: it gives back `4`. How would you write a function that gives back the area of a circle, so that you can use the answer in a further calculation?

## Do

```rust
/// Return the area of a circle with the given radius.
fn circle_area(radius: f64) -> f64 {
    std::f64::consts::PI * radius * radius
}

fn main() {
    let small = circle_area(1.0);
    let large = circle_area(2.0);
    println!("{:.4} {:.4}", small, large);
    println!("The large circle is {:.1} times the small one.", large / small);
}
```

```
3.1416 12.5664
The large circle is 4.0 times the small one.
```

- `-> f64` says that the function returns an `f64`.
- The last expression in the function, with **no semicolon**, is the value that it returns. Adding a semicolon turns it into a statement that returns nothing, and the compiler tells you so.
- `return value;` also works, and is used to leave the function early.
- `///` above a function is a *doc comment*: it describes what the function does. Write one for every function.

What does this function return for `half(8.0)`?

```rust
fn half(x: f64) -> f64 {
    x / 2.0
}
```

[( )] Nothing
[(X)] `4`
[( )] `8`

# Part 3: Scope

## Discuss

If two functions both have a variable called `total`, are they the same variable? Predict what the program below prints before you run it.

## Do

```rust
fn double(x: i32) -> i32 {
    let result = x * 2;
    result
}

fn main() {
    let result = 10;
    let d = double(5);
    println!("{} {}", result, d);
}
```

```
10 10
```

The two `result` variables are separate: each exists only inside its own function (its *scope*). That is why you can write a function without knowing which names the rest of the program uses. A function sees only its parameters and the variables it makes itself, plus constants.

What if you try to use `d` before it is defined, or use `result` from `double` inside `main`? Try it, and read the error: ``cannot find value `result` in this scope`` (the compiler's wording may differ a little).

# Part 4: Functions That Call Functions

## Do

Big problems are solved by combining small functions, each of which does one thing and has a name that says what it is. Here, a weighted average is built from a plain one:

```rust
/// Return the average of two numbers.
fn average(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}

/// Return the weighted average of two scores, where the weights add up to 1.
fn weighted(a: f64, weight_a: f64, b: f64, weight_b: f64) -> f64 {
    a * weight_a + b * weight_b
}

fn main() {
    println!("{}", average(80.0, 90.0));
    println!("{}", weighted(80.0, 0.4, 90.0, 0.6));
    println!("{}", weighted(80.0, 0.5, 90.0, 0.5) == average(80.0, 90.0));
}
```

```
85
86
true
```

Notice that an equal-weight average is just a weighted average with weights that are the same. That means that `average` could call `weighted`, so that the arithmetic lives in only one place. When you find yourself copying code, ask whether it should be a function.

## Testing a Function

A function is easy to test, because you control its input. Here is a test from the testing walk-through, applied to `average`:

```rust
fn average(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn average_of_two() {
        assert!((average(80.0, 90.0) - 85.0).abs() < 1e-9);
    }
}
```

Write a function `celsius_to_fahrenheit(celsius: f64) -> f64` of your own, with a doc comment and two tests (one at 0 and one at 100 degrees), and commit it.


# Self-Check

Try these without running anything, then run them to check.

What does a function return if its last line has a semicolon, as in `x + 1;`?

[( )] `x + 1`
[(X)] Nothing useful: the unit value `()`, and the compiler complains if you promised a number

In `fn area(w: f64, h: f64) -> f64`, which parts are the parameters, and which is the return type?

Write a test for a function `double(n: i32) -> i32` with a normal, a zero, and a negative input.
