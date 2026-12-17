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
    - weight: 6
      description: "Constants M and G declared as final double"
      preemerging: "The constants are not declared, or are typed in the formula only"
      beginning: "Only one constant is declared, or the values are wrong"
      progressing: "Both are final doubles but a capital-letter name or one value is wrong (M is 1.989e30, G is 6.6743015e-11)"
      proficient: "M is a final double equal to 1.989e30 and G is a final double equal to 6.6743015e-11, with capital-letter constant names"
    - weight: 6
      description: "Planet mass m and semi-major axis a from the table"
      preemerging: "No planet values are used"
      beginning: "Values are used for fewer than half of the planets, or values do not match the table"
      progressing: "Values match the table for most planets but one is mistyped"
      proficient: "Each planet has its own double m and a variable (such as venusM and venusA) with the values from the table"
    - weight: 7
      description: "Convert AU to meters with a constant"
      preemerging: "No conversion is done"
      beginning: "The conversion is done with the wrong factor or only for some planets"
      progressing: "The conversion uses 1.49597870700e11 but typed in place instead of a constant, or is missed for one planet"
      proficient: "The factor 1.49597870700e11 is a declared constant and each planet's a is multiplied by it before use"
    - weight: 14
      description: "Implement Kepler's formula T = sqrt(4 pi^2 a^3 / (G(M + m)))"
      preemerging: "The formula is missing or does not compile"
      beginning: "The formula is attempted but has a major error, for example a wrong operator or a dropped term"
      progressing: "The formula is correct for most planets but has one small error (for example, a pow that uses the wrong exponent)"
      proficient: "The formula is correct and computed in separate named steps (numerator, denominator, quotient and square root) for every planet"
    - weight: 5
      description: "Uses Math.sqrt, Math.pow and Math.PI"
      preemerging: "None of these is used and values are typed in"
      beginning: "Math.PI is typed as a number, or ^ is used for powers"
      progressing: "Two of the three are used correctly"
      proficient: "Math.sqrt, Math.pow and Math.PI are all used correctly, with no ^ operator for powers"
    - weight: 7
      description: "Convert T from seconds to days"
      preemerging: "T is printed in seconds"
      beginning: "A conversion is done with the wrong factor"
      progressing: "The factor is right but uses integer division or is typed as one unexplained number"
      proficient: "T is divided by the seconds in a day (24 times 60 times 60) using double arithmetic, so the result is in Earth days"
    - weight: 10
      description: "Print the orbital period for every planet"
      preemerging: "No periods are printed"
      beginning: "Periods are printed for fewer than half of the planets"
      progressing: "Periods are printed for most planets but one is missing or unlabeled"
      proficient: "The program prints a labeled orbital period in days for all nine bodies in the table"
    - weight: 8
      description: "Output matches the table"
      preemerging: "The output is far from the table values (off by more than 10 percent)"
      beginning: "Some planets are within 1 percent of the table and others are not"
      progressing: "Most planets are within 1 percent of the table, with one planet off"
      proficient: "Every printed period is close to the table's approximate length of year (for example, Earth near 365.26 days)"
    - weight: 12
      description: "README answers to the written questions"
      preemerging: "The README has no answers to the bolded or listed questions"
      beginning: "The README answers fewer than half of the questions, or the answers are one-word guesses; questions: the code for a cubed, Math.PI squared, the denominator and the numerator, and which variables change per planet and which are reused"
      progressing: "The README answers most of the questions with correct reasoning, but one is missing or incomplete; questions: the code for a cubed, Math.PI squared, the denominator and the numerator, and which variables change per planet and which are reused"
      proficient: "The README answers every question correctly in full sentences that show your reasoning; questions: the code for a cubed, Math.PI squared, the denominator and the numerator, and which variables change per planet and which are reused"
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted 6 or more days after the due date (after the 10 day window closed), or never submitted"
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)"
      progressing: "Submitted 1 to 2 days after the due date (10 to 20 percent late penalty)"
      proficient: "Submitted on or before the due date and time"
    - weight: 3
      description: "Submission logistics"
      preemerging: "The submission is in the wrong place or format (for example, a project folder, a screenshot, or a link instead of an exported ZIP) and cannot be opened"
      beginning: "The submission is in the right place but is not the exported project ZIP, or more than one conflicting submission was made"
      progressing: "The exported project ZIP was submitted once in the right place, with one minor issue (for example, it was exported before the README was saved, or the ZIP has a different name than the project)"
      proficient: "One exported project ZIP was submitted in the right place, it opens without errors, and it contains the saved README"
    - weight: 4
      description: "All required files included"
      preemerging: "Two or more required files are missing (for example, no README and no source file)"
      beginning: "One required file is missing, or a file is present but empty or does not open; expected: the exported project ZIP, the .java source file(s) and the saved README"
      progressing: "Every required file is present and opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the .java source file(s) and the saved README"
      proficient: "Every required file is present, complete and opens; expected: the exported project ZIP, the .java source file(s) and the saved README"
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "The ZIP is mostly extra material (build output, compiled files, or several old copies of the project)"
      beginning: "The ZIP contains a large amount of extra material (for example, a build or dist folder, or several copies of the project)"
      progressing: "The ZIP contains one or two stray items (for example, a compiled .class file, IDE settings folder, or OS file such as .DS_Store)"
      proficient: "The ZIP contains only the project source, the assignment files and the README, with no build output, compiled files, IDE or OS junk, or duplicate copies"
    - weight: 3
      description: "Organization and formatting"
      preemerging: "Code is not indented or spaced consistently, and the project layout is hard to follow"
      beginning: "Indentation or spacing is inconsistent in several places, or the code is not in a logical order"
      progressing: "Indentation and spacing are consistent with a few isolated slips, and the project layout is logical"
      proficient: "Indentation and spacing are consistent throughout, blocks are in a logical order, and the project layout is clear"
    - weight: 3
      description: "Naming"
      preemerging: "Most names do not follow the course Style Guide (for example, single-letter variable names, or names that do not describe what they hold)"
      beginning: "Several names break the Style Guide, or required names given on this page are not used; planet variables carry the planet name (for example, venusM and venusA)"
      progressing: "Names follow the Style Guide and the required names from this page, with one or two exceptions"
      proficient: "Every class, function and variable name follows the Style Guide (camelCase, descriptive), and every name this page requires is spelled exactly as given; planet variables carry the planet name (for example, venusM and venusA)"
    - weight: 5
      description: "Documentation"
      preemerging: "There is no README and no comments or Javadoc"
      beginning: "A README or comments are present but thin: the README does not say how to run the program, or comments only restate the code"
      progressing: "The README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "The README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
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
