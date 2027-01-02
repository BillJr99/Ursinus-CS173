---
layout: assignment
permalink: /Assignments/DNAMutations
title: "CS173: Intro to Computer Science - DNA Mutations"

info:
  coursenum: CS173
  points: 100
  purpose: "To manipulate strings by looping over their characters and slicing them, and to test your functions first."
  goals:
    - To manipulate String variables
    - To write functions that call other functions
    - To write unit tests with pytest, including edge cases
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Parts 1 and 2 working"
        one: "Neither part runs."
        two: "One of the difference or insert functions works on the examples."
        three: "Both the difference and insert functions give the right results on the examples."
      - description: "Part 3 helper functions started"
        one: "No complement, reverse or antisense code yet."
        two: "One of complement or reverse exists, but it has errors."
        three: "Complement and reverse exist and give the right results on the examples, even if detectAntisense is not done."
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
        three: "Your required names (the functions written so far) are right, and your other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 5
      description: percent_difference
      preemerging: The function does not exist
      beginning: It runs for equal-length strings only
      progressing: It handles lengths, with a division by zero for empty strings
      proficient: Differences are counted position by position, the extra length counts as differences, the result is a fraction of the longer string, and two empty strings give 0.0
    - weight: 5
      description: Use of First Draft Feedback
      preemerging: The final draft leaves the issues raised in the feedback unchanged
      beginning: You started a revision, but the main issue remains
      progressing: You addressed the main issue, but some feedback still applies
      proficient: Your revisions address the feedback on your first draft
    - weight: 10
      description: insert
      preemerging: The function does not exist
      beginning: It inserts only at the beginning or end
      progressing: It inserts in the middle, but loses a character at an edge
      proficient: insert(chain, sub, position) returns the chain with sub placed at the index, and works at 0, in the middle, and at the end
    - weight: 10
      description: complement
      preemerging: The function does not exist
      beginning: Some letters are complemented
      progressing: All four are, but the result is changed in place or has the wrong length
      proficient: Every base is replaced by its complement in a new string of the same length, and the original is unchanged
    - weight: 10
      description: reverse
      preemerging: The function does not exist
      beginning: It reverses with a bug at the ends
      progressing: It works, but uses a method that skips the loop practice, with no comment
      proficient: reverse builds a new string by looping from the last index to the first (slicing may be used to check it, and the README says so)
    - weight: 10
      description: antisense
      preemerging: The function does not exist
      beginning: It does only the complement or only the reverse
      progressing: It does both, but does not call your two functions
      proficient: antisense calls complement and reverse, and antisense("ACAT") is "ATGT"
    - weight: 10
      description: detect_antisense
      preemerging: The function does not exist
      beginning: It finds only an antisense at the start
      progressing: It finds it anywhere, but runs past the end of the chain
      proficient: The search loop stops where the target no longer fits (the bolded questions are answered), and it is correct for a target longer than the chain
    - weight: 10
      description: Tests
      preemerging: No tests
      beginning: Tests for one function
      progressing: Tests for most functions, with no edge cases
      proficient: Every function has a test, including empty strings, positions 0 and the end, and a target longer than the chain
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
      preemerging: Files and folders are named so that their purpose cannot be told
      beginning: Names are inconsistent, or files are in the wrong folders
      progressing: Most of your names are descriptive, and a few depart from your own convention or from names the instructions give
      proficient: Your files, folders, functions and variables use the names the instructions give, and your other names are descriptive and follow one reasonable convention of your choosing (Python conventions are a good choice but are not required), and your repository is easy to navigate
    - weight: 5
      description: Code Style
      preemerging: "Your code is not formatted and departs significantly from the style guide"
      beginning: "Your code is only partly formatted"
      progressing: "Your code is formatted with ruff, except in one or two places"
      proficient: "Your code is formatted with ruff, has no compiler or linter warnings, and follows the course style guide"
  readings:
    - rtitle: "Python Strings Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-strings.md"
  questions:
    - "Why does complement return a new string?"
    - "What should the search loop stop at?"
    - "How do your indices relate to the string lengths?"

tags:
  - strings
  - python

---

## Purpose

DNA is a string of letters, and many questions about it are string questions: how different are two chains, where does a piece fit, and does a pattern appear in its mirror form? In this assignment, you will answer them with functions that loop over strings, in Python. You will also practice writing tests first, and checking your style with `ruff`.

Read the [Python Strings walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-strings.md) first. This assignment gives less help as it goes: Part 1 is given as a worked example, Part 2 gives the signature, and Part 3 gives goals.

## Background

[Nucleic acid (NA) sequences](https://en.wikipedia.org/wiki/Nucleic_acid_sequence) like DNA and RNA are chains of phosphates and sugars that encode genetic information. They mutate through reproduction and through cellular damage (for example, UV light). We write the four DNA bases as A (adenine), C (cytosine), G (guanine), and T (thymine). An example chain is `AATCC`. Each base has a complement: A with T, and C with G.

A substring such as `ACTG` might appear later in the chain in the form of its complement, in reverse. The complement of `ACTG` is `TGAC`, and reversing that gives `CAGT`. In this example, `ACTG` is the *sense*, and `CAGT` is the *antisense*. A chain with this pattern might look like `ACTG...CAGT`, with zero or more bases between.

## What to Do

Run every `python3`, `pytest`, `ruff`, and `pip` command in the course container from [Lab 2](Containers), with the `run` script: from a project folder, `run python3 ...`.


In your `cs173-labs` repository, make a folder `strings/dna` with `dna.py` and `test_dna.py`. The course container already has `pytest` and `ruff`. A `pip install` you run inside the container is gone when the container exits, because the container is thrown away, so use the image's own tools. Write a test before each function, watch it fail, and then write the function.

### Part 1: Percent Difference (worked example)

Given two strings, compute the fraction of positions at which they differ. If the lengths differ, the extra length counts as differences. `"ACCG"` and `"ACTG"` differ by 0.25 (1 of 4), and `"ACCG"` and `"ACCGT"` differ by 0.2 (1 of 5, the length of the longer one). This one is given in full, so that you can see the style:

```python
def percent_difference(a, b):
    """Return the fraction of positions where a and b differ, extra length counted."""
    longest = max(len(a), len(b))
    if longest == 0:
        return 0.0
    differences = abs(len(a) - len(b))
    for i in range(min(len(a), len(b))):
        if a[i] != b[i]:
            differences += 1
    return differences / longest
```

Type it in (do not paste it), run it, and write the test that proves the two examples above.

### Part 2: Inserting a Chain (signature given)

```python
def insert(chain, sub, position):
    """Return chain with the string sub inserted at index position."""
```

`insert("ACCG", "TT", 2)` returns `"ACTTCG"`. Indices start at 0, so `TT` occupies indices 2 and 3 in the result. Use string slices. Test position 0, the middle, and the end.

### Part 3: Detecting an Antisense (goal only)

Your goal: `detect_antisense(chain, sense)` returns `True` when the antisense of `sense` appears anywhere in `chain`. For example, `detect_antisense("ACATGCTATGTA", "ACAT")` is `True`, because the complement of `ACAT` is `TGTA`, whose reverse is `ATGT`, which appears in the chain.

Build it from three smaller functions that you write and test first: `complement(chain)`, `reverse(chain)`, and `antisense(sense)` (which calls the other two). **Why does `complement` return a new string, rather than changing its input?** (Think about what a Python string allows.)

For the search, use a loop over the start positions, and compare slices. `"CGCTG"` cannot contain `"ACC"` starting at the `T`, because there is no room. **What should the loop stop at, in terms of `len(chain)` and `len(target)`?** Draw both strings as grids with the indices numbered, and step through the search on paper first. **How do your indices relate to the lengths?** (Python's `in` operator and `find` would do this in one line; write the loop yourself first, and check it against `in` in a test.)

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `strings/dna/dna.py`, `strings/dna/test_dna.py`, and `strings/dna/README.md` with your answers to every bolded question, and the output of `pytest` and `ruff check .`. No `.venv/` or `__pycache__/`.

**First draft:** a plan and a working start (see the scoring guide above) are due on the first draft date.

## How It Is Graded

The rubric counts each function and your tests, and the submission practices that apply to every assignment: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `pytest` passes, and `ruff check .` reports nothing.
- [ ] Every function has a docstring and a test.
- [ ] The README answers every bolded question.
- [ ] `git status` is clean, and `.venv/` is not committed.
