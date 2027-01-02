---
layout: assignment
permalink: /Assignments/Faces
title: "CS173: Intro to Computer Science - Drawing Faces"

info:
  coursenum: CS173
  points: 100
  purpose: "To write functions with parameters that draw a figure from text (SVG), and to explore the RGB color system."
  goals:
    - To write a function that accepts parameters and draws a figure according to those parameters
    - To explore the composition of colors in the RGB color system
    - To build a larger drawing out of calls to smaller functions
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "One face drawn"
        one: "Nothing is drawn yet."
        two: "A face circle or some features appear, but not all of them."
        three: "A face circle with eyes, nose and smile appears in the window."
      - description: "drawHappyFace started"
        one: "No function yet."
        two: "drawHappyFace exists, but it takes no parameters or still uses fixed numbers."
        three: "drawHappyFace takes x, y and radius, and at least some features are computed from them."
      - description: "Questions for feedback"
        one: "No questions or notes."
        two: "A question or a blocker is described, but not what you tried."
        three: "Specific questions about what is hard, with what you already tried."
      - description: "Submitted on time"
        one: "Submitted two or more days late, or not at all."
        two: "Submitted up to one day late."
        three: "Submitted on or before the due date and time."
      - description: "Documentation, files and organization"
        one: "No README or comments, and the work is not in the form the directions ask for."
        two: "Some comments or a short README, or the files are present but disorganized."
        three: "A short README and comments explain what runs so far, the files are in the exported project, and the code is indented and spaced consistently."
      - description: "Naming"
        one: "Your names ignore what the assignment specifies or are mostly single letters."
        two: "Some of your required names are right, but your other names are unclear or inconsistent."
        three: "Required names are right, and your other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 5
      description: circle Function
      preemerging: No function exists
      beginning: The function exists but is not used by face
      progressing: The function returns an SVG circle, with one parameter ignored
      proficient: circle(cx, cy, r, red, green, blue) returns an SVG circle string with the color from the three numbers, and a test checks its output
    - weight: 5
      description: Use of First Draft Feedback
      preemerging: The final draft leaves the issues raised in the feedback unchanged
      beginning: You started a revision, but the main issue remains
      progressing: You addressed the main issue, but some feedback still applies
      proficient: Your revisions address the feedback on your first draft
    - weight: 10
      description: "face Function: Parameters"
      preemerging: Face has no parameters
      beginning: Face takes a position only
      progressing: Face takes position and size, but the features do not scale
      proficient: face(x, y, radius, color) draws a head, two eyes, two pupils, and a mouth that all scale with the radius
    - weight: 10
      description: "face Function: Composition"
      preemerging: Features are written out by hand in main
      beginning: Face builds the head but pastes feature code
      progressing: Face calls circle for most features
      proficient: Face is built from calls to circle (and one path for the mouth), with no repeated feature code
    - weight: 10
      description: RGB Colors
      preemerging: One color is used everywhere
      beginning: Two colors are used as bare numbers
      progressing: Skin tones vary, but the numbers are not explained
      proficient: At least three different skin tones are used with their red, green, and blue values explained in the README
    - weight: 10
      description: Drawing Several Faces
      preemerging: One face is drawn
      beginning: Two faces are drawn, with copied code
      progressing: Three faces are drawn with a clear call each
      proficient: At least three faces of different positions, sizes, and colors are drawn by calling face, in one SVG document
    - weight: 10
      description: SVG File is Valid
      preemerging: faces.svg is missing
      beginning: The file does not open
      progressing: The file opens, but part of it is missing
      proficient: faces.svg opens in a browser, is well-formed XML with a closed svg tag, and is committed
    - weight: 10
      description: Creativity and Extension
      preemerging: No extension
      beginning: A small change to the starter face
      progressing: One extra feature (hair, glasses, or hat) in a function
      proficient: At least one extra feature is its own function with its own parameters, and the README describes it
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
    - rtitle: "Functions Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-functions.md"
    - rtitle: "Number Systems and Encodings Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-encodings.md"
  questions:
    - "What RGB values did you use for each skin tone, and why?"
    - "What is your extra feature, and what are its parameters?"

tags:
  - functions
  - drawing

---

## Purpose

A function that takes parameters lets you draw many different things with the same code. In this assignment, you will write a function that draws a face at any position, size, and color, and then draw a crowd. You will also meet the RGB color system from the encodings walk-through.

Read the [Functions walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-functions.md) and the [Encodings walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-encodings.md) first. This assignment gives less help as it goes: `circle` is given in full, `face` has a start, and your crowd is goal-only.

## Background: SVG

You need no drawing library. *SVG* is a text format that browsers draw: a circle is one line of text.

```
<circle cx="100" cy="100" r="50" fill="rgb(255,220,177)" stroke="black"/>
```

`cx` and `cy` are the center, `r` is the radius, and `fill` is the color as `rgb(red, green, blue)`, each from 0 to 255. Your program builds a `String` of these lines and writes it to a file, `faces.svg`, that you open in a web browser. The origin `(0, 0)` is the **top-left** corner, and `y` grows **downward**.

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from a project folder use `run cargo run`.

In your `cs173-labs` repository, make `run cargo new faces` inside a folder `functions`.

### Step 1: A circle (given in full)

```rust
/// Return an SVG circle centered at (cx, cy) with radius r, filled with the color (red, green, blue).
fn circle(cx: f64, cy: f64, r: f64, red: u8, green: u8, blue: u8) -> String {
    format!(
        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"rgb({},{},{})\" stroke=\"black\"/>\n",
        cx, cy, r, red, green, blue
    )
}
```

(The `\"` is an escape that puts a double quote inside the string, as in the strings walk-through.) Write a test that checks `circle(1.0, 2.0, 3.0, 10, 20, 30)` contains `rgb(10,20,30)`.

### Step 2: A face (a start)

Here is the start of `face`. It draws a head, and the eyes are for you to finish: each eye is a white circle with a smaller black pupil, placed to the left and right of the center and a little above it. Use fractions of `radius` for every size and offset, so that the face scales:

```rust
/// Return an SVG face centered at (x, y) whose head has the given radius.
fn face(x: f64, y: f64, radius: f64, red: u8, green: u8, blue: u8) -> String {
    let mut svg = circle(x, y, radius, red, green, blue);
    let eye_dx = radius * 0.35; // how far each eye is from the center line
    let eye_y = y - radius * 0.2; // eyes sit above the center
    svg += &circle(x - eye_dx, eye_y, radius * 0.12, 255, 255, 255); // left eye
    // ... right eye, and the two pupils ...
    svg
}
```

A mouth can be a curve: `<path d="M x1 y1 Q cx cy x2 y2" fill="none" stroke="black"/>` draws a curve from `(x1, y1)` to `(x2, y2)` bending toward `(cx, cy)`. Use `format!` to build it from the center and radius. Write a test that a face contains five circles.

### Step 3: A crowd (goal only)

Your goal: a `main` that builds one SVG document, starting with `<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200">` and ending with `</svg>`, containing **at least three faces** of different positions, sizes, and skin colors, made by calling `face`. Write it to `faces.svg` with `std::fs::write`. Open the file in a browser. Choose at least three skin tones, and say in your README what red, green, and blue values you used and why. Then add **one extra feature** of your own as another function, such as hair, glasses, or a hat, with its own parameters, and call it from `face`.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `functions/faces` (with its tests), the `faces.svg` that your program writes, and `functions/FACES.md` that describes your faces, lists each skin color's RGB values, and describes your extra feature. No `target/` folder.

**First draft:** a plan and a working start (see the scoring guide above) are due on the first draft date.

## How It Is Graded

The rubric counts each function, your use of color, the file, and your extension, and the submission practices that apply to every assignment: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `faces.svg` opens in a browser, and shows at least three faces.
- [ ] Changing `radius` in one call changes the whole face.
- [ ] `face` is built from calls to `circle`, with no repeated code.
- [ ] `run cargo test` passes.
- [ ] `git status` is clean, and no `target/` is committed.
