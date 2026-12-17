---
layout: assignment
permalink: /Labs/Kepler
title: "CS173: Intro to Computer Science - Kepler's Third Law"


info:
  coursenum: CS173
  points: 100
  purpose: "To turn a formula from physics into a Rust program, one named step at a time."
  goals:
    - To implement an arithmetic expression into executable code
    - To map variables to expression parameters
  rubric:
    - weight: 60
      description: Algorithm Implementation
      preemerging: The algorithm fails on the test inputs due to major issues, or the program fails to compile and/or run
      beginning: The algorithm fails on the test inputs due to one or more minor issues
      progressing: The algorithm is implemented to solve the problem correctly according to given test inputs, but would fail if executed in a general case due to a minor issue or omission in the algorithm design or implementation
      proficient: A reasonable algorithm is implemented to solve the problem which correctly solves the problem according to the given test inputs, and would be reasonably expected to solve the problem in the general case
    - weight: 30
      description: Code Quality and Documentation
      preemerging: Code commenting and structure are absent, or code structure departs significantly from best practice, and/or the code departs significantly from the style guide
      beginning: Code commenting and structure is limited in ways that reduce the readability of the program, and/or there are minor departures from the style guide
      progressing: Code documentation is present that re-states the explicit code definitions, and/or code is written that mostly adheres to the style guide
      proficient: Code is documented at non-trivial points in a manner that enhances the readability of the program, and code is written according to the style guide
    - weight: 10
      description: Writeup and Submission
      preemerging: An incomplete submission is provided, or the README file submitted is blank
      beginning: The program is submitted, but not according to the directions in one or more ways (for example, because it is lacking a readme writeup or missing answers to written questions)
      progressing: The program is submitted according to the directions with a minor omission or correction needed, including a readme writeup describing the solution and answering nearly all questions posed in the instructions
      proficient: The program is submitted according to the directions, including a readme writeup describing the solution and answering all questions posed in the instructions
  readings:
    - rtitle: "Data Types and Variables Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-types.md"
    - rtitle: "Expressions and Operators Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-expressions.md"
  questions:
    - "What code is required to compute the value of <code>a</code> raised to the power of 3?"
    - "What code is required to compute the value of <code>PI</code> raised to the power of 2?"
    - "What code is required to compute the denominator of Kepler's formula?"
    - "What code is required to compute the numerator of Kepler's formula?"
    - "What variables are different for each planet's computation?  Which variables are re-used for all planets?"
    
tags:
  - math
  
---

## Purpose

[Kepler's Third Law](https://en.wikipedia.org/wiki/Kepler's_laws_of_planetary_motion#Third_law_of_Kepler) relates the orbital period of a body around another body. Because of gravity, bodies in space attract one another, and orbiting objects form a pattern that we can predict. In this lab \[[^1]\], you will compute the orbital period of the planets around the sun, given each planet's mass and the length of its semi-major axis (half the length of the longest chord across the orbital ellipse). Along the way, you will practice declaring variables, writing arithmetic expressions, and building a long calculation out of short, named steps.

The formula relating the orbital period `T` of a planet to its mass `m` and semi-major axis length `a` is:

<span>\\(T = \sqrt{\frac{4 \pi^{2} a^{3}}{G(M + m)}}\\)</span>

There are constants in this formula, with values (given below) that you can plug into your program. To declare a constant in Rust, write:

```rust
const VARIABLE_NAME: f64 = 123.456;
```

The capital letters tell a programmer at a glance that the value never changes.

- <span>\\(M = 1.989 \times 10^{30} kg\\)</span> (the mass of the sun)
    - This is written in Rust as `1.989e30`
- <span>\\(G = 6.6743015 \times 10^{-11} \frac{meters^{3}}{kg \times sec^{2}}\\)</span>
    - This is written in Rust as `6.6743015e-11`

The following table provides your inputs for each planet's mass and semi-major axis length, and an approximate length of the year on that planet in Earth days, to help you check your output. These are approximations, so your values might be a little different, but they should be close.

| Planet | m: Mass (kg) | a: Semi-major Axis Length (AU) | Approximate Length of Year (Earth Days) |
|-|-|-|-|
| Mercury | 3.285e23 | 0.38710 | 87.9693 |
| Venus | 4.867e24 | 0.72333 | 224.7008 |
| Earth | 5.972e24 | 1 | 365.2564 |
| Mars | 6.39e23 | 1.52366 | 686.9796 |
| Jupiter | 1.898e27 | 5.20336 | 4332.8201 |
| Saturn | 5.683e26 | 9.53707 | 10775.599 |
| Uranus | 8.681e25 | 19.1913 | 30687.153 |
| Neptune | 1.024e26 | 30.0690 | 60190.03 |
| Pluto (a dwarf planet) | 1.309e22 | 39.4821 | 90600 |

### Converting Astronomical Units to Meters

An Astronomical Unit (AU) is roughly the distance from the earth to the sun. The constants above use meters, so you need to convert the axis length from AU to meters before you use it in the formula. One AU is about 149,597,870,700 meters, which is `1.49597870700e11`. This is too big for an `i32`, so we use `f64` (a decimal type) for everything in this lab.

### Converting the Orbital Period from Seconds to Days

Kepler's formula gives the orbital period in seconds. To print it in Earth days, divide by the number of seconds in a day: `24.0 * 60.0 * 60.0`. Write it out like that, with a name, so that the number is easy to read and to check.

### Some Examples for Reference

To average two numbers, add them and multiply by `0.5`:

```rust
let x = 6.0;
let y = 12.0;
let average = 0.5 * (x + y);
```

To take the square root of a decimal number `x`, write `x.sqrt()`. To raise `x` to a power `p`, write `x.powi(p)` for a whole-number `p`. The constant <span>\\(\pi\\)</span> is `std::f64::consts::PI`. For example, a circle of radius 6:

```rust
let r: f64 = 6.0;
let r_squared = r.powi(2);
let area = std::f64::consts::PI * r_squared;
let square_root_of_area = area.sqrt();
```

## What to Do

Compute the parts of the formula one at a time, rather than all in one line: the numerator, then the denominator, then the quotient, then the square root. Short steps with good names are easier to read, to check, and to fix. This lab gives you less help as it goes.

### Mercury (given in full)

Make a project with `cargo new kepler` inside your `cs173-labs` repository. Type this program into `src/main.rs`, read each line, and run it with `cargo run`:

```rust
// Kepler's Third Law: the orbital period of Mercury, in Earth days.

fn main() {
    // Constants that are the same for every planet
    const M: f64 = 1.989e30; // mass of the sun, in kg
    const G: f64 = 6.6743015e-11; // gravitational constant
    const METERS_PER_AU: f64 = 1.49597870700e11;
    const SECONDS_PER_DAY: f64 = 24.0 * 60.0 * 60.0;

    // Values that are different for each planet
    let mercury_m = 3.285e23; // mass, in kg
    let mercury_a = 0.38710 * METERS_PER_AU; // semi-major axis, in meters

    // T = sqrt(4 * pi^2 * a^3 / (G * (M + m)))
    let numerator = 4.0 * std::f64::consts::PI.powi(2) * mercury_a.powi(3);
    let denominator = G * (M + mercury_m);
    let period_seconds = (numerator / denominator).sqrt();
    let period_days = period_seconds / SECONDS_PER_DAY;

    println!("Mercury: {:.4} days", period_days);
}
```

```
Mercury: 87.9566 days
```

That is close to the table's 87.9693. Commit it. Then answer the questions in your README: what code computes `a` cubed, what computes the numerator, and what computes the denominator?

### Venus (blanks)

Add Venus to the same program, below Mercury. Reuse the constants, and fill in the blanks:

```rust
    let venus_m = ______;
    let venus_a = ______ * METERS_PER_AU;

    let numerator = 4.0 * std::f64::consts::PI.powi(2) * venus_a.powi(__);
    let denominator = G * (M + ______);
    let period_days = (numerator / denominator).sqrt() / SECONDS_PER_DAY;

    println!("Venus: {:.4} days", period_days);
```

(Rust lets you re-use the names `numerator`, `denominator`, and `period_days` with a new `let`; the new variable hides the old one. You learned about this in the walk-through.) Check your answer against the table: it should be near 224.7.

### The Other Planets (goal only)

Repeat the process for each of the remaining planets, so that your program prints the orbital period in days for all nine bodies in the table. For now, copy and paste your code and change the values, and we will learn an easier way soon. Which variables are different for each planet? Which are the same for all of them? **Answer in your README.**

Comment your code to say what you are doing, using `//`, and format it with `cargo fmt`.

## What to Turn In

Commit your `kepler` project and push it to your `cs173-labs` repository (without the `target/` folder). Include a `README.md` that describes your program and answers every question on this page: what code computes `a` raised to the power of 3, what code computes the numerator, what code computes the denominator, and which variables change from planet to planet. Submit your repository's address.

## How It Is Graded

The rubric above counts whether your program computes each planet's period correctly, how readable and documented the code is, and your README and submission.

## Self-Check

- [ ] `cargo run` prints nine periods that are each close to the table's value.
- [ ] Constants are named in capitals, and the same constants are used for every planet.
- [ ] No planet's calculation is a single long line; the numerator and denominator have their own names.
- [ ] `git status` is clean, and `target/` is not committed.
- [ ] Your README answers every question.

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/)
