<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-ranges.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Ranges and Overflow: Why Numbers Run Out

A computer stores a number in a fixed number of bits, so there is a biggest number it can hold and a smallest. What happens when a calculation goes past the end? This walk-through shows what Rust does, and why some famous bugs happened.

**What you will be able to do**

- Say the range of a type from its number of bits.
- Find the limits of a type in Rust.
- Explain integer overflow, and choose how to handle it.
- Explain why decimal numbers are only approximately stored.

> Every program on this page was compiled and run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: Ranges Come from Bits

## Discuss

A `u8` has 8 bits and no sign, so it holds the values 0 through 255. An `i8` also has 8 bits, but it holds negative numbers too. How many values can an `i8` hold? What do you think its smallest and largest are? Why can a signed type hold one more negative value than positive values?

## Do

Rust tells you the limits of every type:

```rust
fn main() {
    println!("i32: {} to {}", i32::MIN, i32::MAX);
    println!("u8: {} to {}", u8::MIN, u8::MAX);
    println!("i8: {} to {}", i8::MIN, i8::MAX);
    println!("u64 max: {}", u64::MAX);
}
```

```
i32: -2147483648 to 2147483647
u8: 0 to 255
i8: -128 to 127
u64 max: 18446744073709551615
```

A signed type uses one pattern of bits for zero, so it has one more negative number than positive ones: $-128$ through $127$ is 256 values in all.

How many values can a 16-bit type hold?

[( )] 16
[( )] 256
[(X)] 65536

# Part 2: Going Past the End

## Discuss

An odometer on a car rolls over from 999999 back to 000000. A number in a computer behaves the same way if the program lets it. What should a program do when a value is too big? Choices: stop with an error, wrap around to the beginning, or stay at the maximum. Which would you choose for a bank balance? For a video game score? For a clock?

## Do

By default, Rust *stops* when a whole number overflows while you are testing your program (the debug build). Run this one:

```rust
fn main() {
    let level: u8 = 255;
    let next = level + std::env::args().count() as u8;
    println!("{}", next);
}
```

```
thread 'main' (2) panicked at b0.rs:3:16:
attempt to add with overflow
```

(The number in parentheses and the file name in your output will differ.) A program that stops with a clear message is better than one that quietly computes a wrong answer. When you want a different behavior, say so, by choosing a method:

```rust
fn main() {
    println!("{}", 255u8.wrapping_add(1));
    println!("{:?}", 255u8.checked_add(1));
    println!("{:?}", 250u8.checked_add(5));
    println!("{}", 250u8.saturating_add(10));
}
```

```
0
None
Some(255)
255
```

| Method | What it does on overflow |
|-|-|
| `wrapping_add` | Wraps around to the start, like an odometer. |
| `checked_add` | Returns `None` instead of a number, so your program can notice. (`Some(n)` otherwise.) |
| `saturating_add` | Stays at the maximum. |

## Famous Overflows

- **The Pac-Man level 256 glitch.** The game stored the level in one byte. Level 255 plus one wrapped to 0, and the fruit counter drew garbage on half of the screen. See [Map 256](https://pacman.fandom.com/wiki/Map_256_Glitch).
- **Gandhi in Civilization.** A story says that Gandhi's aggression was stored as an unsigned number, and that lowering it below zero wrapped it around to the maximum. The story is probably a legend, but it shows exactly what a `u8` does. Read [the account](https://web.archive.org/web/20190614234826/http://www.geek.com/games/why-gandhi-is-always-a-warmongering-jerk-in-civilization-1608515/) and decide whether you believe it.

```rust
fn main() {
    let aggression: u8 = 1;
    let after_reform = aggression.wrapping_sub(2);
    println!("{}", after_reform);
}
```

```
255
```

What is `0u8.wrapping_sub(1)`?

[( )] -1
[(X)] 255
[( )] 0

# Part 3: How Long Does a Counter Last?

## Do

Unix computers count time in seconds since January 1, 1970. If that count is held in an `i32`, it runs out. How long does that take? A year is about 31,557,600 seconds:

```rust
fn main() {
    let seconds_per_year = 365.25 * 24.0 * 60.0 * 60.0;
    println!("i32 lasts {:.1} years", i32::MAX as f64 / seconds_per_year);
    println!("i64 lasts {:.3e} years", i64::MAX as f64 / seconds_per_year);
}
```

```
i32 lasts 68.0 years
i64 lasts 2.923e11 years
```

An `i32` counter that started in 1970 runs out in 2038. A 64-bit counter lasts far longer than the age of the universe (about $1.4 \times 10^{10}$ years). This is why new software uses 64 bits for time.

# Part 4: Decimals Are Approximate

## Discuss

A `f64` has 64 bits, but it must cover very small and very large decimal numbers, so it cannot store most of them exactly. Predict what `0.1 + 0.2` prints.

## Do

```rust
fn main() {
    println!("{}", 0.1 + 0.2);
    println!("{}", 0.1_f32 + 0.2_f32);
    println!("{:.20}", 0.1_f64);
    println!("{:e}", f64::MAX);
}
```

```
0.30000000000000004
0.3
0.10000000000000000555
1.7976931348623157e308
```

The last line is the largest `f64`, in scientific notation: `1.7976931348623157e308` means $1.8 \times 10^{308}$. A `f32` has half the bits, so it has about 7 digits of precision, where an `f64` has about 15. A bigger type can hold bigger values and more precise values, and uses more memory.

This is why we never test two decimals with `==`. Instead, check that they are close (you saw this in the testing walk-through).

Fill in the table with the limits from Rust, by running a program that prints them:

| Type | Bits | Values | Range |
|-|-|-|-|
| `i32` | 32 | $2^{32}$ | -2147483648 to 2147483647 |
| `i64` | 64 | ____ | ____ |
| `f32` | 32 | ____ | about $\pm 3.4 \times 10^{38}$ |
