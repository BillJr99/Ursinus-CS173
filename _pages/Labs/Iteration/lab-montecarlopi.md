---
layout: assignment
permalink: /Labs/MonteCarloPi
title: "CS173: Intro to Computer Science - Estimating Pi with Monte Carlo Simulation"

info:
  coursenum: CS173
  points: 100
  purpose: "To use loops and a library of random numbers to estimate pi, and to see how the answer improves as the number of points grows."
  goals:
    - To use iteration to solve problems while avoiding the need to write duplicate code
    - To use random numbers in a simulation
    - To test a result that is only approximately right
  rubric:
    - weight: 10
      description: Geometry Questions
      preemerging: The questions are not answered
      beginning: One of the area questions is answered
      progressing: Both areas are answered, with a minor error
      proficient: The area of the square (1) and of the circle (pi/4, about 0.785) are given, with the ratio explained
    - weight: 10
      description: Random Points and the Circle Test
      preemerging: No points are generated
      beginning: Points are generated, but the circle test is wrong (such as comparing to the wrong center)
      progressing: The test is correct, with an off-by-radius or boundary slip
      proficient: Each point (x, y) in the unit square is tested as inside the circle by its distance from (0.5, 0.5) being at most 0.5
    - weight: 10
      description: Counting With a Loop
      preemerging: The points are written out by hand
      beginning: A loop exists but the count is not kept
      progressing: The count is kept, with a loop variable that is reused badly
      proficient: One loop generates the points and a tally counts those inside, with no repeated code
    - weight: 10
      description: estimate_pi Function
      preemerging: There is no function
      beginning: The function exists, but it prints instead of returning
      progressing: The function returns the estimate, but the number of points is fixed
      proficient: estimate_pi(points) returns 4 times the fraction inside, and is called for every size
    - weight: 10
      description: Table of Estimates
      preemerging: No results are shown
      beginning: One size is shown
      progressing: Several sizes are shown, but not 10 to 1,000,000
      proficient: Estimates for 10, 100, 1,000, 10,000, 100,000 and 1,000,000 points are printed in a table and copied into the README
    - weight: 10
      description: Analysis in the README
      preemerging: No analysis
      beginning: The README says the estimate changes
      progressing: The README says it improves with more points, without evidence
      proficient: The README uses your table to say how the estimate and the error change as the number of points grows, and why each run differs
    - weight: 10
      description: Test
      preemerging: No test exists
      beginning: A test exists but cannot pass
      progressing: A test passes, but the tolerance is not justified
      proficient: A test checks that one million points give pi within 0.01, and the README says why not a tighter bound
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
    - rtitle: "Iteration Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-iteration.md"
  questions:
    - "What are the area of the square and the area of the circle?"
    - "How does the estimate change as the number of points grows?"
    - "Why is the estimate never exactly pi?"

tags:
  - iteration
  - simulation

---

## Purpose

In this lab, you will use iteration to avoid writing (and debugging, and fixing, and maintaining) the same code over and over again. Specifically, you will estimate the value of <span>\\(\pi\\)</span> using iteratively generated random numbers.

Read the [Iteration walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-iteration.md) first. This lab gives less help as it goes: the setup is given in full, the loop has blanks, and the experiment is goal-only.

## Background

Imagine a unit square with a circle inscribed. The circle's diameter is 1, because the square's side is 1. **What are the area of the square and the area of the circle?** See [this article](https://academo.org/demos/estimating-pi-monte-carlo/) for an animation of the estimate.

If you throw points at random into the square, some land inside the circle and all of them land inside the square. Given enough points, the ratio of points inside the circle to all the points approximates the ratio of the areas:

<span>\\(\frac{A_{circle}}{A_{square}} = \frac{\pi \times 0.5^{2}}{1^{2}} = \frac{\pi}{4}\\)</span>

So <span>\\(\pi \approx 4 \times \frac{\text{points inside the circle}}{\text{total points}}\\)</span>. For example, if 785 of 1000 points land inside the circle, the estimate is <span>\\(4 \times 785 / 1000 = 3.14\\)</span>. A point `(x, y)` is inside the circle if its distance from the center `(0.5, 0.5)` is at most `0.5`: <span>\\(\sqrt{(x - 0.5)^2 + (y - 0.5)^2} \le 0.5\\)</span>.

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from a project folder use `run cargo run`.

In your `cs173-labs` repository, make `run cargo new montecarlo` inside a folder `iteration`.

### Step 1: Add a library (given in full)

Rust programs use libraries called *crates*. Rust's standard library has no random numbers, so you will use the popular `rand` crate. In your project folder, run:

```
run cargo add rand
```

This adds a line to the `[dependencies]` section of `Cargo.toml`, such as `rand = "0.10"`. The next `run cargo build` downloads and compiles the crate for you. Then find out how to use it, which is a skill that you will use for the rest of your career: open [docs.rs/rand](https://docs.rs/rand), and read the front page. Find the function `rand::rng()` and the method `random()`. Use them like this:

```rust
use rand::RngExt;

fn main() {
    let mut rng = rand::rng();
    let x: f64 = rng.random(); // a random decimal from 0 up to (not including) 1
    println!("{}", x);
}
```

Run it a few times. The number changes each time. In the iteration walk-through, you saw why: a *pseudo-random* generator makes numbers from a formula, and `rand` seeds it from your computer for you.

### Step 2: Estimate with a loop (blanks)

Fill in the blanks. Call `rng.random()` twice per point, once for `x` and once for `y`:

```rust
use rand::RngExt;

/// Estimate pi by dropping `points` random points into the unit square.
fn estimate_pi(points: u32) -> f64 {
    let mut rng = rand::rng();
    let mut inside = 0;
    for _ in 0..______ {
        let x: f64 = rng.random();
        let y: f64 = ______;
        let dx = x - 0.5;
        let dy = y - 0.5;
        if (dx * dx + dy * dy).sqrt() <= ______ {
            inside += 1;
        }
    }
    4.0 * inside as f64 / points as f64
}
```

Call it with 10 points, print the result, and commit.

### Step 3: The experiment (goal only)

Your goal: print a table of the estimate for 10, 100, 1,000, 10,000, 100,000, and 1,000,000 points, using **one loop** over those sizes (no copied calls). Copy the table into your README. Then answer: how does the estimate change as the number of points grows? Why does the answer change every time you run it? **Why is the estimate never exactly pi?**

Write one test that checks that one million points estimate pi to within 0.01 (the test is random, so the bound must be loose enough to pass every time). Explain in your README why the bound is 0.01 and not 0.000001.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `iteration/montecarlo` (with its test) and `iteration/README.md` with your answers and the table. No `target/` folder.

## How It Is Graded

The rubric counts the geometry, the loop, the function, the experiment, your analysis, and your test, and the submission practices that apply to every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `run cargo run` prints six estimates, each near 3.14, and `run cargo test` passes.
- [ ] There is one loop for the points and one for the sizes, and no repeated code.
- [ ] Your README has the table and answers every bolded question.
- [ ] `git status` is clean, and no `target/` is committed.
