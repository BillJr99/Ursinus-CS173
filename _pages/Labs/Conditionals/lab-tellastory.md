---
layout: assignment
permalink: /Labs/TellAStory/Conditionals
title: "CS173: Intro to Computer Science - Tell a Story with Conditionals"

info:
  coursenum: CS173
  points: 100
  purpose: "To use boolean variables, conditionals, and user input to place an item in a Venn diagram and to write an interactive story."
  goals:
    - To use conditionals to solve problems enabling custom control flow
    - To read user input from the console
    - To combine boolean expressions with and, or, and not
  rubric:
    - weight: 10
      description: Venn Diagram Drawing
      preemerging: No diagram is submitted
      beginning: A diagram is submitted, but it does not have three overlapping sets
      progressing: A three-set diagram is submitted, but a region has no item
      proficient: A three-set diagram is submitted with at least one item in each of the seven regions, as an image in the repository
    - weight: 15
      description: "Venn Diagram Program: Booleans"
      preemerging: The program does not use boolean variables
      beginning: Some sets are boolean variables, with a gap
      progressing: Three boolean variables are used, with minor naming issues
      proficient: Three well-named boolean variables, one per set, are set from the item's properties
    - weight: 15
      description: "Venn Diagram Program: Conditionals"
      preemerging: No conditional is used
      beginning: The program reports only some regions
      progressing: The program reports all seven regions, with one wrong
      proficient: The program uses if / else if / else (or match) so that every one of the seven regions is reported correctly, and the outside region too
    - weight: 10
      description: "Story: Three Inputs"
      preemerging: The story reads no input
      beginning: The story reads one input
      progressing: The story reads two inputs, or three that do not change the story
      proficient: The story reads at least three inputs, and each one changes what happens next
    - weight: 10
      description: "Story: Input Handling"
      preemerging: Input is read without trim, so no answer matches
      beginning: The story handles only the exact expected answers
      progressing: Unexpected answers get a response, but one path ends the program badly
      proficient: Input is trimmed, unexpected answers get a sensible response, and no path panics
    - weight: 5
      description: "Story: Decision on Earlier Choices"
      preemerging: No decision depends on an earlier answer
      beginning: One decision depends on the last answer
      progressing: One decision depends on an answer from earlier in the story
      proficient: At least one decision depends on two or more earlier answers (using && or ||, or a saved variable)
    - weight: 5
      description: Test Plan
      preemerging: There is no test plan
      beginning: A test plan lists one path
      progressing: A test plan lists most paths
      proficient: The README lists every path through the story and the answers that reach each, and you ran each one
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
    - rtitle: "Booleans and Conditionals Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-conditionals.md"
  questions:
    - "Why does the order of the else if branches matter in the Venn diagram program?"
    - "Which decision in your story depends on more than one earlier answer?"

tags:
  - conditionals

---

## Purpose

Conditionals let a program choose what to do next. In this lab, you will use boolean variables and `if` statements to place an item in a Venn diagram, and then use conditionals and user input to write an interactive story \[[^1]\].

Read the [Booleans and Conditionals walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-conditionals.md) first. This lab gives less help as it goes: Part 1 gives the first step in full and blanks for the next, and Part 2 gives only the goal.

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from a project folder use `run cargo run`.

In your `cs173-labs` repository, make `run cargo new venn` and `run cargo new story` inside a folder `conditionals`.

### Part 1: Implementing a Venn Diagram

1. **Draw it.** Draw a [three-way Venn diagram](https://www.educationworld.com/tools_templates/D_venn3_2) of your choice. For example, [this one](https://www.buzzfeed.com/tessafahey/actor-venn-diagram) sorts characters by whether they have been in the Marvel Cinematic Universe, won an academy award, and performed on Broadway. Whatever you choose, make sure at least one item fits into each of the seven regions. Draw it in any program, or on paper and take a picture. Save it in the repository as `conditionals/venn.png` (or `.jpg`).
2. **Set the sets (given in full).** For one item, make a boolean variable for each set. Here is an example for an actor:

```rust
fn main() {
    // Properties of one item (change these to test each region)
    let in_marvel_movie = true;
    let won_academy_award = false;
    let performed_on_broadway = true;

    // Place the item in the diagram
    if in_marvel_movie && won_academy_award && performed_on_broadway {
        println!("Region 1: all three");
    } else if in_marvel_movie && won_academy_award {
        println!("Region 2: Marvel and Academy Award only");
    } else if in_marvel_movie && performed_on_broadway {
        println!("Region 3: Marvel and Broadway only");
    }
    // ... more regions go here
}
```

{:start="3"}
3. **Finish the regions (blanks).** Fill in the missing branches. Region 4 is "Academy Award and Broadway only", regions 5 to 7 are one set only, and region 8 is the outside of all three:

```rust
    } else if ______ && ______ {
        println!("Region 4: Academy Award and Broadway only");
    } else if in_marvel_movie {
        println!("Region 5: Marvel only");
    } else if ______ {
        println!("Region 6: Academy Award only");
    } else if ______ {
        println!("Region 7: Broadway only");
    } else {
        println!("Region 8: none of the three");
    }
```

   Because the checks run from the top, `else if in_marvel_movie` is only reached when the two-set checks above it failed. Explain in your README why order matters here.

{:start="4"}
4. **Test every region.** Change the three booleans to reach each region in turn, and note in your README which values reach which region.

### Part 2: An Interactive Story (goal only)

In `conditionals/story`, write a program that tells an interactive story. Your goal:

- At least **three** times, ask the player a question and read their answer (a choice to walk into a room, pick up an object, talk to someone, and so on).
- Each answer changes what happens next.
- At least once, a decision depends on **two or more earlier answers**, which you can store in variables and combine with `&&` or `||`.
- Every unexpected answer gets a sensible response, and nothing panics.
- Be creative.

Reading input is covered in the walk-through (`read_line`, `trim`). To save typing, write a small function once and call it each time:

```rust
fn ask(question: &str) -> String {
    println!("{}", question);
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).expect("could not read input");
    answer.trim().to_lowercase()
}
```

Then `let door = ask("Do you open the red door or the blue door?");` stores the answer, in lower case, so that `"RED"` and `"red"` match.

### Hints

- Check your formatting with `run cargo fmt`, and read any warnings from `run cargo build`.
- To try a path without typing, send input to your program: `printf 'red\nyes\n' | run cargo run`.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `conditionals/venn.png`, `conditionals/venn`, `conditionals/story`, and a `conditionals/README.md` with: the region table for Part 1, your answer on why order matters, and a map of every path through your story with the answers that reach it. No `target/` folders.

## How It Is Graded

The rubric counts the diagram, the boolean variables, the conditionals, the story's inputs and decisions, your test plan, and the submission practices that apply to every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] Each of the eight regions can be reached, and you tried each.
- [ ] The story has at least three inputs, and each changes what happens.
- [ ] You typed an unexpected answer at each prompt, and nothing crashed.
- [ ] `run cargo fmt` and `run cargo build` run with no warnings.
- [ ] `git status` is clean, and no `target/` is committed.

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/) and adapted from a Java version.
