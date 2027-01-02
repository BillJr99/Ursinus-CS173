---
layout: assignment
permalink: /Assignments/ASCIIArt
title: "CS173: Intro to Computer Science - ASCII Art"

info:
  coursenum: CS173
  points: 100
  purpose: "To use nested loops over a grid of pixels, and to build a program from small tested functions."
  goals:
    - To store an image as a list of lists
    - To write nested loops that stay inside the grid
    - To parameterize a program by block size
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Per-pixel character mapping runs"
        one: "No output yet."
        two: "Characters print, but not from the nearest greyscale value."
        three: "Each pixel prints the character with the nearest greyscale value."
      - description: "Block averaging started"
        one: "No block code yet."
        two: "A block loop exists but it averages the wrong pixels or runs out of bounds."
        three: "A block loop averages non-overlapping blocks with width and height as parameters, even if the edges are not done."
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
        three: "Your required names (the ASCIIArt.java file and any methods written so far) are right, and your other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 10
      description: read_pgm
      preemerging: No function
      beginning: The file opens, but the rows are wrong
      progressing: Rows are right, with brightness not scaled to 0-1
      proficient: read_pgm returns a list of rows of 0.0 to 1.0 values, using the width, height, and maximum from the file header
    - weight: 10
      description: char_for
      preemerging: No function
      beginning: Returns a fixed character
      progressing: Chooses by brightness, with an off-by-one at an end
      proficient: char_for maps 0.0 to the darkest character and 1.0 to the lightest, with the character list as a named constant
    - weight: 10
      description: block_average
      preemerging: No function
      beginning: Averages a block that is always full size
      progressing: Averages most blocks, but fails at the right or bottom edge
      proficient: block_average averages any block, stops at the edges, and divides by the number of pixels actually used
    - weight: 5
      description: Use of First Draft Feedback
      preemerging: The final draft leaves the issues raised in the feedback unchanged
      beginning: You started a revision, but the main issue remains
      progressing: You addressed the main issue, but some feedback still applies
      proficient: Your revisions address the feedback on your first draft
    - weight: 15
      description: to_ascii Loops
      preemerging: No loops over blocks
      beginning: One character per pixel
      progressing: Blocks are used, with the size written into the loops
      proficient: Nested loops visit every non-overlapping block, and the block height and width are parameters (default 8 and 4)
    - weight: 10
      description: Correct Output
      preemerging: No output
      beginning: Output is distorted or cut off
      progressing: Output is right for one image
      proficient: The sample image and one image of your own come out recognizable at the right proportions
    - weight: 10
      description: Tests
      preemerging: No tests
      beginning: One test
      progressing: Tests with no edge cases
      proficient: Tests for char_for at both ends, block_average at an edge, the output size, and read_pgm with a tiny file made in the test
    - weight: 5
      description: Submitted on time
      preemerging: Not submitted before it closes, 10 days after the due date.
      beginning: Submitted two or more days late, before it closes. The 10% per day late penalty also applies.
      progressing: Submitted up to one day late. The 10% late penalty also applies.
      proficient: Submitted on or before the due date and time.
    - weight: 5
      description: "Submission Logistics: All Files Included"
      preemerging: Several required files are missing, so the work cannot be run or graded
      beginning: One or two required files are missing, and the grader had to ask for them
      progressing: All required files are present, with a minor omission (such as the README or a test file)
      proficient: Every file the instructions list is in the repository, and the repository address was submitted as directed
    - weight: 5
      description: "Submission Logistics: Nothing Extraneous"
      preemerging: The repository holds build output, editor files, secrets, or copied code that is not yours
      beginning: Build output or stray files (such as target/, __pycache__/, or .DS_Store) are committed
      progressing: One unneeded file is present
      proficient: Only the requested files are committed, and build output and editor files are ignored by .gitignore
    - weight: 5
      description: Documentation
      preemerging: There is no README and no comments
      beginning: The README or the comments are present but do not describe the work
      progressing: The README describes the work and answers most questions, and comments are present but mostly restate the code
      proficient: The README describes what was done and how to run it and answers every question, and comments explain non-obvious steps and every function has a doc comment
    - weight: 5
      description: Organization and Naming
      preemerging: Files and folders are named so that their purpose cannot be told
      beginning: Names are inconsistent, or files are in the wrong folders
      progressing: Names are clear, with a few that depart from the conventions in the instructions
      proficient: Files, folders, functions and variables are named as the instructions direct and by Python conventions, and the repository is easy to navigate
    - weight: 5
      description: Code Style
      preemerging: The code is not formatted and departs significantly from the style guide
      beginning: The code is only partly formatted
      progressing: The code is formatted with ruff, with minor departures
      proficient: The code is formatted with ruff, has no compiler or linter warnings, and follows the course style guide
  readings:
    - rtitle: "Lists and Dictionaries Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md"
  questions:
    - "What happens to your picture if you use a block that is 4 tall and 4 wide, and why?"

tags:
  - grids
  - python

---

## Purpose

An image is a grid of numbers, and a grid of numbers is a list of lists. In this assignment \[[^1]\], you will turn an image into text: *ASCII art*, in which characters that use more ink stand for darker parts of the picture. You will practice nested loops, grids, and writing a program in small, tested functions.

Read the [Lists and Dictionaries walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md) (the grids part) first. The help fades as you go: two functions are given, one has a signature, and the main function is goal-only.

## Background

A *grayscale* image stores one number per pixel, from 0 (black) to 255 (white). We scale it to 0.0 to 1.0. Row 0 is the top of the image, so `image[r][c]` is the pixel in row `r` and column `c`. A text character is about twice as tall as it is wide, so we use one character for each block of pixels that is 8 tall and 4 wide. The average brightness of the block chooses the character: a dense character like `@` for dark, and a space for white.

## What to Do

Run every `python3`, `pytest`, `ruff`, and `pip` command in the course container from [Lab 2](Containers), with the `run` script: from a project folder, `../run python3 ...`.


In your `cs173-labs` repository, make `grids/ascii` with `ascii_art.py` and `test_ascii_art.py`. Download [`sample.pgm`]({{ site.baseurl }}/files/asmt-asciiart-py/sample.pgm) into the folder. It is a *PGM* image in text form: the first line is `P2`, then the width and height, then the maximum value, then every pixel.

### Part 1: Read the image and choose a character (given in full)

Type these in, run them in the Python prompt, and read each line. Write a test for each (the PGM test can write a tiny file with `tmp_path`).

```python
CHARS = "@%#*+=-:. "  # darkest to lightest


def read_pgm(path):
    """Return a PGM (P2 text) image as a list of rows of values from 0.0 (black) to 1.0 (white)."""
    with open(path) as f:
        tokens = f.read().split()
    width, height, top = int(tokens[1]), int(tokens[2]), int(tokens[3])
    values = [int(t) / top for t in tokens[4:]]
    return [values[r * width:(r + 1) * width] for r in range(height)]


def char_for(brightness):
    """Return the character whose darkness best matches a brightness from 0.0 to 1.0."""
    index = round(brightness * (len(CHARS) - 1))
    return CHARS[index]
```

### Part 2: Average a block (signature given)

```python
def block_average(image, top, left, height, width):
    """Return the average of the pixels in a block, stopping at the image edge."""
```

Use two nested loops over the rows `top` up to `top + height`, and the columns `left` up to `left + width`. **Stop at the edge of the image**: the rightmost and bottommost blocks are often smaller than the rest, and `image[r][c]` outside the grid is an error. Count the pixels that you add, and divide by that count, not by `height * width`. Test a full block and an edge block of a 2 by 2 image.

### Part 3: The picture (goal only)

Write `to_ascii(image, block_height=8, block_width=4)` that returns the whole picture as one string, with one line of characters for each row of blocks, using your two functions. The block sizes must be parameters, not numbers in the loops. Print `to_ascii(read_pgm("sample.pgm"))`. You should see a bright circle, with a dark ring around it, on a background that brightens to the right. **What happens to your picture if you use a block that is 4 tall and 4 wide, and why?** Write tests for the output size, and for an all-white image.

### Extension

Make or find a small PGM image of your own (many image programs can save PGM, or the `numpy` library can help you write one), and convert it. Try a different character list. Say in your README what you changed and what you saw.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `grids/ascii/ascii_art.py`, `test_ascii_art.py`, the images you used, and `README.md` with your answers, and the output from your program for at least one image. No `.venv/` or `__pycache__/`.

**First draft:** a plan and a working start (see the scoring guide above) are due on the first draft date.

## How It Is Graded

The rubric lists each function, your output, and your tests, and the submission practices for every assignment: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `pytest` passes, and `ruff check .` reports nothing.
- [ ] No out-of-range error at the image edges.
- [ ] Changing the block size changes the picture, and nothing else in your code.
- [ ] `git status` is clean.

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/) and adapted from a Java version.
