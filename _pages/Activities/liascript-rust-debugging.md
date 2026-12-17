<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-debugging.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Debugging Rust Programs

Every program has bugs, including yours, mine, and the people's who write the tools you use. What separates a patient programmer from a frustrated one is a method. This walk-through gives you one: read the message, make a guess, check the guess with evidence, and fix one thing at a time.

**What you will be able to do**

- Read a compiler error and a runtime panic, and find the line they point to.
- Print values with `println!` and `dbg!` to see what a program is really doing.
- Stop a program at a line with a debugger (`gdb`), and inspect its variables.
- Explain what happened, and say why the fix works.

> Every program on this page was compiled and run in a fresh Rust container before it was published. In the debugger part, the container had `gdb` installed; on your own machine, install it with your package manager, or use `rust-gdb` or `rust-lldb` if they came with Rust.

# Part 1: The Method

## Discuss

You wrote a program, and it prints the wrong answer. What do you do first? Most people change something and run it again. Why is that a bad plan? Write down the steps you would take in order, then compare with the method here.

## Do

1. **Reproduce it.** Run the program with the same input, and see the wrong answer yourself.
2. **Read the message.** If there is an error, read all of it, from the top.
3. **Guess.** Say what you think is wrong, in a sentence: "I think `slope` is 0 because...".
4. **Check the guess with evidence.** Print a value, or stop the program and look.
5. **Fix one thing, run it again.** If the answer changes, you learned something, whether or not it is right.

Which of these is the *most* useful thing to bring when you ask for help?

[( )] "It doesn't work."
[(X)] The error message, the line, what you tried, and what you expected
[( )] A screenshot of the whole screen

# Part 2: Reading Errors

## Discuss

The compiler reports mistakes before your program ever runs. A *runtime error* appears while it is running. Which do you think is easier to fix, and why?

## Do

Here is a program with a compile error. Run it.

```rust
fn main() {
    let message = "Hello"
    println!("{}", message);
}
```

The compiler says (shortened):

```
error: expected `;`, found `println`
 --> src/main.rs:2:26
  |
2 |     let message = "Hello"
  |                          ^ help: add `;` here
```

Read it in order: the kind of problem (`expected ;`), the file and line (`src/main.rs:2`), and a picture of the line with an arrow where the compiler got confused. Often the real mistake is at the line *before* the one the compiler points to, because it only noticed when the next line started.

Now a runtime error. This program computes seats left in a room:

```rust
fn seats_left(capacity: u32, enrolled: u32) -> u32 {
    capacity - enrolled
}

fn main() {
    println!("{} seats left", seats_left(30, 28));
    println!("{} seats left", seats_left(30, 34));
}
```

```
2 seats left
thread 'main' (2) panicked at src/main.rs:3:5:
attempt to subtract with overflow
```

The first line worked. The second panicked: `u32` cannot be negative, and `30 - 34` would be. The message gives the file, line, and column. Run with `RUST_BACKTRACE=1 cargo run` to see which function called which. What should the function do when more students are enrolled than seats? That is a decision, not a bug in the arithmetic.

Which line does a panic message point to?

[( )] The line you typed last
[(X)] The line where the program stopped, in the file shown

# Part 3: Looking with println! and dbg!

## Discuss

When you cannot tell what a program is doing, make it tell you. If a program computed `6` instead of `6.5`, which values would you print to find out where the half went?

## Do

This program should compute the slope of a line through two points. The slope of a line from `(1, 2)` to `(4, 3)` is `1/3`. Run it:

```rust
// Compute the slope of the line through two points.
fn main() {
    let x1: i32 = 1;
    let y1: i32 = 2;
    let x2: i32 = 4;
    let y2: i32 = 3;

    let xdiff = x2 - x1;
    let ydiff = y2 - y1;
    let slope = ydiff / xdiff;

    println!("The slope is {}", slope);
}
```

```
The slope is 0
```

We expected about 0.33. Guess first: what could make `1 / 3` come out as `0`? Check your guess by printing the inputs with `dbg!`, which prints the value, the variable's name, and the line:

```rust
// Compute the slope of the line through two points.
fn main() {
    let x1: i32 = 1;
    let y1: i32 = 2;
    let x2: i32 = 4;
    let y2: i32 = 3;

    let xdiff = x2 - x1;
    let ydiff = y2 - y1;
    let slope = dbg!(ydiff) / dbg!(xdiff);

    println!("The slope is {}", slope);
}
```

```
[src/main.rs:10:17] ydiff = 1
[src/main.rs:10:31] xdiff = 3
The slope is 0
```

The inputs are right. Both are whole numbers, so `1 / 3` is whole-number division, which is `0`. You saw this in the expressions walk-through. The fix is to convert to decimals first (`ydiff as f64 / xdiff as f64`). Remove the `dbg!` calls when you are done; they are for you, not for the finished program.

# Part 4: Stopping the Program with a Debugger

## Discuss

`println!` makes you re-run the program each time you want to see another value. A *debugger* lets you pause the program at a line and look at everything, then step forward one line at a time. When would that be better than printing?

## Do

Build with debug information (the default for `cargo build`), then start the debugger on the program. Type these commands at the `(gdb)` prompt (here they are run as a script so that you can see the output):

```
$ cargo build
$ gdb target/debug/slope
(gdb) break src/main.rs:10
(gdb) run
Breakpoint 1, slope::main () at src/main.rs:10
10	    let slope = ydiff / xdiff;
(gdb) print xdiff
$1 = 3
(gdb) print ydiff
$2 = 1
(gdb) next
(gdb) next
12	    println!("The slope is {}", slope);
(gdb) print slope
$3 = 0
(gdb) print ydiff as f64 / xdiff as f64
$4 = 0.33333333333333331
(gdb) quit
```

| Command | What it does |
|-|-|
| `break FILE:LINE` | Stop when the program reaches that line (a *breakpoint*). |
| `run` | Start the program. |
| `print EXPRESSION` | Show a value, or a calculation on values (a "watch" of an expression). |
| `next` | Run one line, stepping over function calls. |
| `info locals` | Show every variable in the current function. |
| `continue` | Run until the next breakpoint. |
| `quit` | Leave the debugger. |

A debugger shows you the *state* at one moment. Notice that in the last command we calculated a value that the program never computed, to check that our fix would work before we typed it.

Which command shows every variable in the function you are stopped in?

[( )] `next`
[(X)] `info locals`
[( )] `continue`

# Part 5: Your Turn

## Do

Here is a program that converts Celsius to Fahrenheit. It should print `104 F` for 40 degrees, but it does not. Find out why using the method above: reproduce, guess, check with `dbg!` or the debugger, fix.

```rust
fn main() {
    let celsius: i32 = 40;
    let fahrenheit = celsius * (9 / 5) + 32;
    println!("{} C is {} F", celsius, fahrenheit);
}
```

```
40 C is 72 F
```

Write down your guess before you check it. Then write one sentence that says what the bug was, and one that says why your fix works. This sentence is what you will turn in as part of the Debugging lab.
