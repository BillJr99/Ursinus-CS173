---
layout: assignment
permalink: /Labs/DropLowest
title: "CS173: Intro to Computer Science - Dropping the Lowest Score"

info:
  coursenum: CS173
  points: 100
  purpose: "To search a list, count the work done, and compare a search with a sort."
  goals:
    - To search a list for its smallest item
    - To avoid changing the caller's list
    - To compare two solutions and measure their work
  rubric:
    - weight: 10
      description: generate_random_list
      preemerging: No function
      beginning: Returns a fixed list
      progressing: Random, with the wrong count or range
      proficient: generate_random_list(n, rng) returns n values from 0 to 100, drawn from the generator passed in
    - weight: 15
      description: find_lowest
      preemerging: No function
      beginning: Returns the value, not the index
      progressing: Finds the lowest, but fails for one item or ties
      proficient: Returns the index of the lowest score with a loop that keeps the best so far, starting from the first item, and the first index wins a tie
    - weight: 10
      description: Counting Passes
      preemerging: Not counted
      beginning: Counted in the wrong place
      progressing: Counted, but off by one
      proficient: The number of loop passes is returned or printed, and the README explains why it is n - 1
    - weight: 10
      description: drop_lowest_average
      preemerging: No function
      beginning: Removes the wrong item
      progressing: Right answer, but it changes the input list
      proficient: Removes the lowest score from a copy, returns the average of the rest, and leaves the original list as it was
    - weight: 10
      description: Sorted Version
      preemerging: Not written
      beginning: Sorts, but drops the wrong end
      progressing: Right, with a loop where a slice is simpler
      proficient: drop_lowest_sorted sorts a copy and averages all but the first, and a test shows that it agrees with the loop version
    - weight: 10
      description: Tiny Lists
      preemerging: Crashes on empty
      beginning: Handles an empty list only
      progressing: Handles one case
      proficient: Empty and one-item lists return 0.0 instead of an error, and a test shows it
    - weight: 5
      description: Growth Experiment
      preemerging: No experiment
      beginning: One size
      progressing: Several sizes, no conclusion
      proficient: Passes for 10, 100, and 1,000 items are in the README with a sentence about how they grow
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
    - "Why does the return go after the loop?"
    - "How does the number of passes grow?"

tags:
  - searching
  - python

---

## Purpose

Dropping the lowest score is a common rule, and doing it well uses a search, a loop that keeps the best so far, and a decision about changing a list or copying it. In this lab, you will write that search, count its work, and then solve the same problem a second way by sorting.

Read the [Lists and Dictionaries walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md) (the searching and sorting part) first. The help fades as you go: Step 1 is given, Step 2 has a signature, and Step 3 is goal-only.

## What to Do

Run every `python3`, `pytest`, `ruff`, and `pip` command in the course container from [Lab 2](Containers), with the `run` script: from a project folder, `../run python3 ...`.


In your `cs173-labs` repository, make `searching/droplow` with `droplow.py` and `test_droplow.py`.

### Step 1: A list of random scores (given in full)

```python
import random


def generate_random_list(n, rng):
    """Return a list of n random scores between 0 and 100."""
    return [rng.uniform(0, 100) for _ in range(n)]
```

Pass in `random.Random(3)` so that a test or a README can repeat the numbers. Type it in, and write a test for the length and the range.

### Step 2: Find the lowest (signature given)

```python
def find_lowest(scores):
    """Return the index of the lowest score and the number of loop passes used to find it."""
```

Keep the index of the lowest score seen so far. Start with index 0 (the first item is "the one to beat"), loop over the rest, and replace the index when you see something lower. Count each pass of the loop. Return both at the end, as `return lowest, passes`. **Why does the `return` go after the loop, and not inside it?** Test `[5, 2, 9]` (index 1, 2 passes), a list with a tie (the first lowest wins), and a list of one item.

### Step 3: Drop it (goal only)

Write `drop_lowest_average(scores)` that returns the average after removing the lowest score, **without changing the list that was passed in** (work on a copy: `list(scores)`). An empty list or a one-item list returns 0.0. Then write `drop_lowest_sorted(scores)` that sorts a copy and averages everything after the first item, and a test that the two functions agree on a random list (compare decimals with `pytest.approx`).

Finally, run `find_lowest` on random lists of 10, 100, and 1,000 items. **How does the number of passes grow, and what does that tell you about searching a list that is 100 times longer?** Put the numbers in your README.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `searching/droplow/droplow.py`, `test_droplow.py`, and `README.md` with your pass counts and the answers to the bolded questions. No `.venv/` or `__pycache__/`.

## How It Is Graded

The rubric lists each function and your experiment, and the submission practices for every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `pytest` passes, and `ruff check .` reports nothing.
- [ ] The list you pass in is the same after the call.
- [ ] The two versions agree on random lists.
- [ ] `git status` is clean.
