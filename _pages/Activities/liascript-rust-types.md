<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-types.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->

# Your First Rust Program: Data Types and Variables

A program is a list of instructions, written in a language the computer can turn into something it can run. In this walk-through, you will read a short Rust program, run it, change it, and learn what *types* and *variables* are.

**What you will be able to do**

- Name the main parts of a Rust program.
- Explain that all data is stored as bits, and that a type decides what the bits mean.
- Declare variables with `let`, and say when you need `mut`.
- Pick the right primitive type for a value.

> Every program on this page was compiled and run in a fresh Rust container before it was published, so the output shown is what you should get. Type each one yourself: make a project with `cargo new types`, put the code in `src/main.rs`, and run `cargo run`.

# Part 1: Hello, World

## Discuss

Look at this program before you run it. Which parts do you think are instructions, and which are just structure? Circle anything you cannot explain.

```rust
fn main() {
    // println! prints a line of text
    println!("Hello World!");
    println!("Have a great day.");
}
```

## Do

Run it:

```
Hello World!
Have a great day.
```

- `fn main() { ... }` defines a *function* named `main`. Every Rust program starts running at `main`. The curly braces `{ }` enclose what belongs to it.
- `println!("...")` prints a line of text. The `!` means it is a *macro*, a kind of function that the compiler expands. You will use it constantly.
- `//` starts a *comment*: text for people, which the compiler ignores.
- Each instruction ends with a semicolon `;`.

What do you think happens if you leave out a semicolon? Try it, and read the compiler's message. In Rust the message is usually a helpful hint, not an insult.

# Part 2: Everything Is Bits

## Discuss

A computer stores everything as *bits*: each one is a 1 or a 0. A single bit has two values. Two bits have four (`00`, `01`, `10`, `11`). How many values can eight bits hold? How many for sixteen? Write down the pattern, and then check below.

## Do

Each bit you add doubles the number of values. So *n* bits hold $2^n$ values.

| Type | Bits | Values it can hold |
|-|-|-|
| `bool` | 1 (stored in a byte) | 2 (`true`, `false`) |
| `u8` | 8 | $2^8$ = 256 |
| `i32` | 32 | $2^{32}$, about 4.3 billion |
| `i64` | 64 | $2^{64}$ |
| `f64` | 64 | decimal numbers, to about 15 significant digits |

A data type is discrete because it has a finite number of bits. That is why there is a biggest `i32` and a smallest one. We will look at what happens at the edge in the next session.

How many different values can a 10-bit number hold?

[( )] 20
[(X)] 1024
[( )] 100

# Part 3: Primitive Types

## Discuss

Think about the data in your own life: your age, your height, your name, whether you are enrolled. Which of these are whole numbers? Which need a decimal point? Which are not numbers at all? Make a list of four, with the type you would use for each.

## Do

```rust
fn main() {
    let participants: i32 = 40;
    let height_in_meters: f64 = 1.75;
    let is_enrolled: bool = true;
    let grade_letter: char = 'A';
    let name: &str = "Ursinus";

    println!("{} students in a class of {}", participants, name);
    println!("height {} m, enrolled {}, grade {}", height_in_meters, is_enrolled, grade_letter);
}
```

```
40 students in a class of Ursinus
height 1.75 m, enrolled true, grade A
```

| Type | Use | Example |
|-|-|-|
| `i32` | Whole numbers (negative or positive) | `let participants: i32 = 40;` |
| `u32`, `u8`, ... | Whole numbers that are never negative | `let age: u32 = 19;` |
| `f64` | Numbers with a decimal point | `let height: f64 = 1.75;` |
| `bool` | `true` or `false` | `let ok: bool = true;` |
| `char` | One character, in single quotes | `let c: char = 'A';` |
| `&str` | Text, in double quotes | `let s: &str = "hi";` |

In `println!`, each `{}` is a blank that the next value fills in. Rust needs to be told the type of everything, but most of the time it can work out the type from the value, so you can leave off `: i32` and write `let participants = 40;`. When you leave it off, whole numbers are `i32` and decimals are `f64`.

Which type would you use for a count of students?

[( )] `f64`
[(X)] `i32`
[( )] `char`

# Part 4: Variables

## Discuss

A *variable* is a name for a value that the program remembers. When you change a variable, does the old value stay anywhere? A variable on paper is crossed out and rewritten. Is that how a variable behaves in your head? Compare with your neighbor.

## Do

In Rust, a variable made with `let` cannot change unless you say so with `mut` (short for *mutable*). Try this program as it is, then read the error:

```rust
fn main() {
    let score = 10;
    score = score + 5;
    println!("{}", score);
}
```

The compiler stops with an error that includes ``cannot assign twice to immutable variable `score` ``, and suggests `let mut score`. Make the change:

```rust
fn main() {
    let mut score = 10;
    println!("score starts at {}", score);
    score = score + 5;
    println!("score is now {}", score);
}
```

```
score starts at 10
score is now 15
```

Why does Rust make you ask for this? A value that cannot change is one less thing for you to track while debugging. Use `mut` only for the variables that need it.

Two other things to know:

- **Constants** are values that never change, and they are named in capitals: `const SECONDS_PER_DAY: u32 = 86400;`
- **Shadowing** lets you reuse a name with `let` again, even with a different type. The old value is hidden, not changed:

```rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{}", spaces);
}
```

```
3
```

Which of these lines changes a variable called `count` that was declared with `let mut`?

[( )] `let count = 5;`
[(X)] `count = 5;`
[( )] `const count = 5;`

# Part 5: Putting It Together

## Do

Write a program, with no skeleton this time, that declares a variable for your age in years and prints it. Then change it to print how many *months* old you are. What type did you choose? Why? Compare your program with the person next to you, and see whether you chose differently.

Commit your program to your `cs173-labs` repository when it runs.
