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
    - weight: 10
      description: Constants
      preemerging: Values are typed into formulas as bare numbers
      beginning: Some constants are named, but not in capitals or not as f64
      progressing: All needed constants are named, with a minor inconsistency
      proficient: M, G, meters per AU, and seconds per day are named constants in capitals, declared once and reused
    - weight: 10
      description: Unit Conversions
      preemerging: Neither conversion is made
      beginning: One conversion (AU to meters, or seconds to days) is made
      progressing: Both are made, with one error
      proficient: The axis is converted from AU to meters and the period from seconds to days, each with a named constant
    - weight: 15
      description: Kepler's Formula (Mercury)
      preemerging: The formula is not implemented
      beginning: The formula is implemented but the answer is far from 87.97 days
      progressing: The answer is close, with a minor error
      proficient: The result is within 0.1 percent of the table for Mercury, computed as separate named steps
    - weight: 10
      description: Venus
      preemerging: Venus is missing
      beginning: Venus is present but incorrect
      progressing: Venus is correct, but the variable names collide or are unclear
      proficient: Venus prints about 224.7 days with clearly named variables
    - weight: 10
      description: All Nine Bodies
      preemerging: Only one or two bodies are printed
      beginning: Several bodies are printed
      progressing: Seven or eight of nine are printed correctly
      proficient: All nine periods are printed and each is close to the table value
    - weight: 5
      description: Readable Steps
      preemerging: The formula is one long line
      beginning: Some parts are named
      progressing: Most parts are named
      proficient: Numerator, denominator, and quotient each have their own names
    - weight: 10
      description: README Questions
      preemerging: The questions are not answered
      beginning: One or two are answered
      progressing: Most are answered
      proficient: Every question is answered, including which variables change per planet
    - weight: 5
      description: Submitted on time
      preemerging: Not submitted before it closes, 10 days after the due date.
      beginning: Submitted two or more days late, before it closes. The 10% per day late penalty also applies.
      progressing: Submitted up to one day late. The 10% late penalty also applies.
      proficient: Submitted on or before the due date and time.
    - weight: 5
      description: "Submission Logistics: All Files Included"
      preemerging: "Several required files are missing, so your work cannot be run or graded"
      beginning: "One or two required files are missing, and you had to be asked for them"
      progressing: "You included every required file but one minor item (such as the README or a test file)"
      proficient: "Every file the instructions list is in your repository, and you submitted the repository address as directed"
    - weight: 5
      description: "Submission Logistics: Nothing Extraneous"
      preemerging: "Your repository holds build output, editor files, secrets, or copied code that is not yours"
      beginning: "You committed build output or stray files (such as target/, __pycache__/, or .DS_Store)"
      progressing: "You included one unneeded file"
      proficient: "You committed only the requested files, and .gitignore keeps build output and editor files out"
    - weight: 5
      description: Documentation
      preemerging: "You included no README and no comments"
      beginning: "Your README or comments exist but do not describe your work"
      progressing: "Your README describes your work and answers most questions, and your comments mostly restate the code"
      proficient: "Your README describes what you did and how to run it and answers every question, your comments explain the non-obvious steps, and every function has a doc comment"
    - weight: 5
      description: Organization and Naming
      preemerging: "Files and folders are named so that their purpose cannot be told"
      beginning: "Names are inconsistent, or files are in the wrong folders"
      progressing: "Most of your names are descriptive, and a few depart from your own convention or from names the instructions give"
      proficient: "Your files, folders, functions and variables use the names the instructions give, and your other names are descriptive and follow one reasonable convention of your choosing (Rust conventions are a good choice but are not required), and your repository is easy to navigate"
    - weight: 5
      description: Code Style
      preemerging: "Your code is not formatted and departs significantly from the style guide"
      beginning: "Your code is only partly formatted"
      progressing: "Your code is formatted with cargo fmt, except in one or two places"
      proficient: "Your code is formatted with cargo fmt, has no compiler or linter warnings, and follows the course style guide"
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

Run every `cargo` command in the course container from [Lab 2](Containers): from the repository root use `run cargo new`, and from a project folder use `run cargo run`.

Compute the parts of the formula one at a time, rather than all in one line: the numerator, then the denominator, then the quotient, then the square root. Short steps with good names are easier to read, to check, and to fix. This lab gives you less help as it goes.

### Mercury (given in full)

Make a project with `run cargo new kepler` inside your `cs173-labs` repository. Type this program into `src/main.rs`, read each line, and run it with `run cargo run`:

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

Comment your code to say what you are doing, using `//`, and format it with `run cargo fmt`.

## What to Turn In

Commit your `kepler` project and push it to your `cs173-labs` repository (without the `target/` folder). Include a `README.md` that describes your program and answers every question on this page: what code computes `a` raised to the power of 3, what code computes the numerator, what code computes the denominator, and which variables change from planet to planet. Submit your repository's address.

## How It Is Graded

The rubric above counts whether your program computes each planet's period correctly, how readable and documented the code is, and your README and submission.

## Self-Check

- [ ] `run cargo run` prints nine periods that are each close to the table's value.
- [ ] Constants are named in capitals, and the same constants are used for every planet.
- [ ] No planet's calculation is a single long line; the numerator and denominator have their own names.
- [ ] `git status` is clean, and `target/` is not committed.
- [ ] Your README answers every question.

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/)
