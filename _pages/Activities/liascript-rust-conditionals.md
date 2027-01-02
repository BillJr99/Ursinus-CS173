<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-conditionals.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Booleans and Conditionals in Rust

Until now, every line of your programs ran, in order. A program that makes choices is much more useful. In this walk-through, you will build the true-or-false questions a program can ask, and use them to run different code for different answers.

**What you will be able to do**

- Write boolean expressions with comparison and logical operators.
- Use `if`, `else if`, and `else` to choose between paths.
- Use `match` to choose between many values.
- Read a line of input from the user.
- Simplify a condition with De Morgan's laws.

> Every program on this page was compiled and run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: Boolean Expressions

## Discuss

A *boolean* has exactly two values: `true` and `false`. What questions about a person could a program answer with a boolean? Think of three, such as "is this person 18 or older?".

## Do

```rust
fn main() {
    let age = 19;
    let has_ticket = true;

    println!("{}", age >= 18);
    println!("{}", age == 21);
    println!("{}", age != 21);
    println!("{}", age >= 18 && has_ticket);
    println!("{}", age < 13 || age > 65);
    println!("{}", !has_ticket);
}
```

```
true
false
true
true
false
false
```

- `==` means equal to, as in `age == 21`, and `!=` means not equal to.
- `<`, `<=`, `>`, and `>=` compare order, as in `age >= 18`.
- `&&` means *and*: both sides must be true, as in `age >= 18 && has_ticket`.
- `||` means *or*: at least one side is true, as in `age < 13 || age > 65`.
- `!` means *not*: it flips `true` and `false`, as in `!has_ticket`.

A single `=` *assigns*, and a double `==` *compares*. Mixing them up is a common mistake, and Rust usually catches it.

If `a` is `true` and `b` is `false`, what is `a && b`?

[( )] `true`
[(X)] `false`

# Part 2: if, else if, else

## Discuss

You are writing a program that tells people what to wear. What do you ask first? In what order should you ask the questions, and does the order change the answer?

## Do

```rust
fn main() {
    let temperature = 50.0;

    if temperature > 90.0 {
        println!("It's going to be hot out!");
    } else if temperature > 50.0 {
        println!("It's going to be comfortable.");
    } else if temperature > 32.0 {
        println!("It's above freezing!");
    } else {
        println!("It's freezing out!");
    }
}
```

```
It's above freezing!
```

Rust checks each condition from the top, runs the first block whose condition is `true`, and skips the rest. At exactly 50, `temperature > 50.0` is false, so it falls to the next. This is a *boundary*, the kind of value you test.

In Rust, `if` is an *expression*: it has a value, so you can use it to choose a value:

```rust
fn main() {
    let score = 82;
    let label = if score >= 90 { "A" } else if score >= 80 { "B" } else { "C or below" };
    println!("{}", label);
}
```

```
B
```

A condition must be a `bool`. Writing `if score { ... }` with a number is an error in Rust.

What does the first program print when `temperature` is `95.0`?

[( )] It's freezing out!
[(X)] It's going to be hot out!
[( )] Nothing

# Part 3: match

## Do

When you compare one value against many choices, `match` is cleaner than a long chain of `else if`:

```rust
fn main() {
    let day = 3;
    let name = match day {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 | 5 => "Thursday or Friday",
        6..=7 => "Weekend",
        _ => "Not a day",
    };
    println!("{}", name);
}
```

```
Wednesday
```

- Each line is a *pattern*, an arrow `=>`, and the result.
- `4 | 5` means "4 or 5", and `6..=7` means "6 through 7".
- `_` matches anything else. Rust makes you cover every possible value, so you cannot forget a case.

# Part 4: Reading Input

## Discuss

A story that reads what the player types is a program that talks back. What would you ask the player first? What should happen if they type something you did not expect?

## Do

```rust
use std::io;

fn main() {
    println!("You enter a dark cave. Go left or right?");
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).expect("could not read input");
    let answer = answer.trim();

    if answer == "left" {
        println!("You find a treasure chest.");
    } else if answer == "right" {
        println!("You meet a sleeping dragon.");
    } else {
        println!("You stand still, and the cave swallows you.");
    }
}
```

Run it with `run cargo run`, and type `left`. It prints:

```
You enter a dark cave. Go left or right?
You find a treasure chest.
```

- `String::new()` makes an empty piece of text, and `mut` lets the input be stored in it.
- `read_line(&mut answer)` waits for the user to press Enter, and stores what they typed, *including the newline*.
- `.trim()` removes the newline and spaces. Without it, `"left\n"` never equals `"left"`.

To read a number, convert the text with `parse`:

```rust
use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("could not read input");
    match line.trim().parse::<i32>() {
        Ok(age) => println!("Next year you will be {}.", age + 1),
        Err(_) => println!("That is not a whole number."),
    }
}
```

Typing `19` prints `Next year you will be 20.`, and typing `abc` prints `That is not a whole number.`.

Why do we call `.trim()` on the input?

[( )] To make it uppercase
[(X)] To remove the newline the user typed with Enter
[( )] To make it shorter

# Part 5: Simplifying Conditions

## Discuss

"You may not enter unless you have a ticket and are over 18." What does a person have to do to be *denied* entry? Say it as a sentence, then as a boolean expression.

## Do

De Morgan's laws say how `!` passes through `&&` and `||`:

- `!(a && b)` is the same as `!a || !b`
- `!(a || b)` is the same as `!a && !b`

You can check this by trying every combination:

```rust
fn main() {
    for a in [true, false] {
        for b in [true, false] {
            let same = !(a && b) == (!a || !b);
            println!("a={} b={} same={}", a, b, same);
        }
    }
}
```

```
a=true b=true same=true
a=true b=false same=true
a=false b=true same=true
a=false b=false same=true
```

(You have not seen `for` yet; it repeats the block for each value. We will meet it soon.) A table of every combination like this is called a *truth table*:

| `a` | `b` | `a && b` | `a \|\| b` |
|-|-|-|-|
| false | false | false | false |
| false | true | false | true |
| true | false | false | true |
| true | true | true | true |

For which values of `a` and `b` is `a || b` false?

# Part 6: Putting It Together

## Do

With no skeleton, write a program that reads a score from the user and prints a letter grade, with these cutoffs: 90 and up is an A, 80 and up is a B, 70 and up is a C, and anything else is an F. Test it with the boundaries (89, 90, 79, 80) and a value that is not a number. Commit your program.


# Self-Check

Try these without running anything, then run them to check.

If `x` is 5, what does `x > 3 && x < 5` give?

[( )] `true`
[(X)] `false`

If `score` is 85, which branch runs in `if score >= 90 { "A" } else if score >= 80 { "B" } else { "C" }`?

[( )] A
[(X)] B
[( )] C

Which test is easier to get wrong at the boundary: `score > 90` or `score >= 90`? Say why, and write a test for the value 90.
