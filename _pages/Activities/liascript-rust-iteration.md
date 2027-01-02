<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-iteration.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Iteration in Rust: while, for, and loop

Computers are good at doing the same thing many times without getting bored. A *loop* repeats a block of code. In this walk-through, you will meet Rust's three kinds of loop, and learn when to use each.

**What you will be able to do**

- Write a `while` loop, and say when it stops.
- Write a `for` loop over a range of numbers or the characters of a string.
- Use `loop` with `break` for a repeat that ends in the middle.
- Keep a running total or tally while looping.
- Nest one loop inside another.
- Generate pseudo-random numbers, and use them in a simulation.

> Every program on this page was compiled and run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: while

## Discuss

How would you print the numbers 5, 4, 3, 2, 1 and "Liftoff!" without writing six `println!` lines? What would you have to keep track of, and when would you stop?

## Do

```rust
fn main() {
    let mut count = 5;
    while count > 0 {
        println!("{}", count);
        count -= 1;
    }
    println!("Liftoff!");
}
```

```
5
4
3
2
1
Liftoff!
```

A `while` loop has three parts that you must get right:

1. **Setup:** a variable that starts at a value (`let mut count = 5;`).
2. **Condition:** a boolean checked before every pass (`count > 0`). When it becomes false, the loop ends.
3. **Update:** something in the body that moves toward ending (`count -= 1;`).

Forget the update, and the loop never ends (an *infinite loop*). Press Ctrl+C in the terminal to stop it.

What does this loop print?

```rust
let mut x = 1;
while x < 20 {
    x = x * 2;
}
println!("{}", x);
```

[( )] 20
[(X)] 32
[( )] 16

# Part 2: for

## Discuss

Counting loops are so common that there is a shorter way to write them. The three parts of the `while` loop (setup, condition, update) always sit in different places in the code. What would a loop look like that puts them together?

## Do

```rust
fn main() {
    for i in 1..=5 {
        println!("{} squared is {}", i, i * i);
    }

    let mut total = 0;
    for n in 1..=100 {
        total += n;
    }
    println!("sum 1 to 100: {}", total);

    for even in (0..10).step_by(2) {
        print!("{} ", even);
    }
    println!();
}
```

```
1 squared is 1
2 squared is 4
3 squared is 9
4 squared is 16
5 squared is 25
sum 1 to 100: 5050
0 2 4 6 8 
```

- `1..=5` is a *range* that includes both ends (1, 2, 3, 4, 5). `1..5` stops before the end (1, 2, 3, 4).
- The loop variable (`i`) takes the next value on every pass. You never write the update.
- `total` is an *accumulator*: it starts at zero, and each pass adds to it.
- `(0..10).step_by(2)` counts by twos.

You can also loop over the characters of a string:

```rust
fn main() {
    let word = "banana";
    let mut count = 0;
    for c in word.chars() {
        if c == 'a' {
            count += 1;
        }
    }
    println!("{} has {} a's", word, count);

    for (i, c) in word.chars().enumerate() {
        println!("{}: {}", i, c);
    }
}
```

```
banana has 3 a's
0: b
1: a
2: n
3: a
4: n
5: a
```

`enumerate()` gives you the position along with each character.

How many times does `for i in 0..4` run its block?

[( )] 5
[(X)] 4
[( )] 3

# Part 3: loop and break

## Do

Sometimes you want to repeat until something happens in the middle of the block, such as the user typing "quit". `loop` repeats forever, until you `break`:

```rust
fn main() {
    let mut n = 27;
    let mut steps = 0;
    loop {
        if n == 1 {
            break;
        }
        if n % 2 == 0 {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }
        steps += 1;
    }
    println!("reached 1 in {} steps", steps);
}
```

```
reached 1 in 111 steps
```

- `break` leaves the loop. `continue` skips to the next pass.
- Use `for` when you know how many passes, `while` when a condition decides, and `loop` when the decision comes in the middle.

# Part 4: Nested Loops

## Do

A loop can contain another loop. The inner one runs completely for every pass of the outer one:

```rust
fn main() {
    for row in 1..=4 {
        for _ in 0..row {
            print!("*");
        }
        println!();
    }
}
```

```
*
**
***
****
```

The `_` means "I do not need this variable". How many times does `print!("*")` run in all? (1 + 2 + 3 + 4 = 10.) Nested loops are how you draw grids, and how you compare every pair of things.

# Part 5: Randomness and Simulation

## Discuss

A computer cannot flip a coin. It follows steps, so it can only make numbers that *look* random. These *pseudo-random* numbers come from a formula that scrambles the previous number. If you start with the same *seed*, you get the same numbers. Why might that be useful for testing, and not useful for a game?

## Do

Rust's standard library has no random numbers. In the Monte Carlo lab you will use the `rand` crate, a library from the Rust community. To see what such a library does inside, here is a short formula that you can read (a *linear congruential generator*). Copy it as it is:

```rust
/// Return the next pseudo-random decimal number in [0, 1), and update the seed.
fn next_random(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed >> 11) as f64 / (1u64 << 53) as f64
}

fn main() {
    let mut seed = 42;
    let mut heads = 0;
    for _ in 0..1000 {
        if next_random(&mut seed) < 0.5 {
            heads += 1;
        }
    }
    println!("{} heads in 1000 flips", heads);
}
```

```
495 heads in 1000 flips
```

(`&mut seed` lets the function change your `seed` variable; copy the pattern for now.) Run it, and you will get exactly this number every time, because the seed is always 42. Change the seed, and the answer changes. What number of heads would you expect? Does 495 look reasonable? Run it with 10 flips, and then 1,000,000, and see how the *fraction* of heads changes. You will use this to estimate pi in the Monte Carlo lab.


# Self-Check

Try these without running anything, then run them to check.

How many times does `for i in 1..4` run its block?

[( )] 4
[(X)] 3
[( )] 5

What is `total` after this loop?

```rust
let mut total = 0;
for n in 1..=4 {
    total += n;
}
```

[( )] 6
[(X)] 10
[( )] 24

Why does `while count > 0` loop forever if you forget to change `count` inside it?
