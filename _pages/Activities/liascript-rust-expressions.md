<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-expressions.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->

# Expressions and Operators in Rust

An *expression* is a piece of code that produces a value, like `6 + 4`. Programs are built from expressions and the variables that hold what they produce. This walk-through covers arithmetic, what happens when types are mixed, and how a variable changes over time.

**What you will be able to do**

- Write arithmetic expressions and predict their results.
- Explain the difference between whole-number and decimal division.
- Convert between numeric types with `as`.
- Use `f64` methods such as `sqrt` and `powi`.
- Track a variable's value from one line to the next.

> Every program on this page was compiled and run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published. Type each one yourself in a project made with `run cargo new`.

# Part 1: Operators

## Discuss

Before you run anything, predict: what is `6 / 4`? What about `6.0 / 4.0`? Write your answers down and keep them for comparison.

## Do

```rust
fn main() {
    let sum = 6 + 4;
    let difference = 3.1 - 5.0;
    let product = 5.2 * 2.0;
    let whole_quotient = 5 / 2;
    let decimal_quotient = 5.0 / 2.0;
    let remainder = 5 % 2;

    println!("{} {} {} {} {} {}", sum, difference, product, whole_quotient, decimal_quotient, remainder);
}
```

```
10 -1.9 10.4 2 2.5 1
```

| Operation | Operator | Example |
|-|-|-|
| Addition | `+` | `6 + 4` |
| Subtraction | `-` | `3.1 - 5.0` |
| Multiplication | `*` | `5.2 * 2.0` |
| Division | `/` | `5 / 2` is `2`, but `5.0 / 2.0` is `2.5` |
| Remainder | `%` | `5 % 2` is `1` |

Dividing two whole numbers gives a whole number: the part after the decimal point is thrown away. Dividing decimals gives a decimal. This is the single most common surprise for new programmers, so run it and see it for yourself.

What is `7 / 2`?

[( )] 3.5
[(X)] 3
[( )] 4

# Part 2: Mixing Types

## Discuss

Suppose you have `let total: i32 = 7;` and `let count: i32 = 2;`, and you want the average, `3.5`. How could you get a decimal answer from two whole numbers? Come up with at least two ways before you read on.

## Do

Rust will not mix whole numbers and decimals on its own. Adding an `i32` and an `f64` is a compile error, because the compiler wants you to say what you mean. You say it with `as`:

```rust
fn main() {
    let total: i32 = 7;
    let count: i32 = 2;

    let wrong = total / count;
    let right = total as f64 / count as f64;

    println!("{} versus {}", wrong, right);
    println!("{}", 3.99 as i32);
}
```

```
3 versus 3.5
3
```

Notice that `3.99 as i32` is `3`: converting to a whole number cuts off the decimal part and does not round. Is that what you would want for a grade?

What goes in the blank to make this print 2.5?

```rust
let x = 5;
let average = x ____ / 2.0;
```

[( )] `as i32`
[(X)] `as f64`
[( )] `as char`

# Part 3: Order and Compound Assignment

## Do

Operators have an order, as in math: `*`, `/`, and `%` come before `+` and `-`. Parentheses override it.

```rust
fn main() {
    let a = 2 + 3 * 4;
    let b = (2 + 3) * 4;
    println!("{} {}", a, b);

    let mut x = 10;
    x += 5;
    x -= 3;
    x *= 2;
    println!("{}", x);
}
```

```
14 20
24
```

`x += 5` is shorthand for `x = x + 5`. Rust has no `++` operator, so use `x += 1`.

# Part 4: Math Methods

## Do

Decimal numbers have methods for the common math functions. A method is called with a dot, after the value:

```rust
fn main() {
    let a: f64 = 3.0;
    println!("{}", a.powi(3));
    println!("{}", 16.0_f64.sqrt());
    println!("{:.4}", std::f64::consts::PI);
    println!("{}", (2.0_f64).max(7.5));
}
```

```
27
4
3.1416
7.5
```

- `a.powi(3)` raises `a` to a whole-number power (`powf` takes a decimal power).
- `.sqrt()` is the square root.
- `std::f64::consts::PI` is pi, as a constant.
- `{:.4}` in `println!` prints four digits after the decimal point.

How would you write the distance between two points, `(x1, y1)` and `(x2, y2)`? Write it out on paper first, then in a program, and check it on two points whose distance you know, such as `(0, 0)` and `(3, 4)`, where the answer is `5`.

# Part 5: Tracing a Variable

## Discuss

A variable holds one value at a time, and an update replaces the old one. As a group of three, choose a whole number and pass it to the person on your left. If it is even, divide it by 2. If it is odd, replace it with `3x + 1`. Keep going until you reach 1. How many steps did it take? How would you keep track of the number of steps, and the values along the way?

## Do

Here is that process, partly written. Run it with the number 6:

```rust
fn main() {
    let mut x = 6;
    let mut steps = 0;
    while x != 1 {
        if x % 2 == 0 {
            x = x / 2;
        } else {
            x = 3 * x + 1;
        }
        steps += 1;
        println!("step {}: {}", steps, x);
    }
}
```

```
step 1: 3
step 2: 10
step 3: 5
step 4: 16
step 5: 8
step 6: 4
step 7: 2
step 8: 1
```

You have not seen `while` or `if` yet, but you can read them. Which variable counts the steps? On paper, trace the variables `x` and `steps` after each line for the first three steps.

Write, with no skeleton, a program that computes the number of weeks until you graduate, from a variable that holds the number of years remaining, and prints it with a label.


# Self-Check

Try these without running anything, then run them to check.

What is `7 / 2` in Rust, with whole numbers?

[( )] 3.5
[(X)] 3
[( )] 4

What is `7.0 / 2.0`?

[(X)] 3.5
[( )] 3
[( )] An error

What is `10 % 4`?

[( )] 2.5
[(X)] 2
[( )] 6
