---
layout: assignment
permalink: /Labs/ArrayAveraging
title: "CS173: Intro to Computer Science - Averaging Lists of Grades"

info:
  coursenum: CS173
  points: 100
  purpose: "To use lists and functions so that a calculation works for any number of values."
  goals:
    - To store collections of values in lists
    - To write functions that take lists
    - To compute equal and weighted averages
  rubric:
    - weight: 10
      description: compute_equal_average
      preemerging: No function
      beginning: Sums, but does not divide
      progressing: Averages, but an empty list crashes
      proficient: Returns the sum divided by the length, and 0.0 for an empty list
    - weight: 10
      description: compute_weighted_average
      preemerging: No function
      beginning: Multiplies, but does not add
      progressing: Adds, with weights and averages mixed up
      proficient: Returns the sum of each average times its weight, by looping over positions
    - weight: 10
      description: Grades in Lists
      preemerging: One variable per grade
      beginning: Some categories are lists
      progressing: Most are lists, with one hard-coded
      proficient: Each syllabus category is a list, and no averaging code is repeated
    - weight: 10
      description: Syllabus Weights
      preemerging: No weights
      beginning: Weights are in the middle of the code
      progressing: Weights are in a list, but do not match the syllabus
      proficient: Weights match the syllabus table, sit in one list near the top, and add up to 1
    - weight: 10
      description: Any Number of Grades
      preemerging: Needs a fixed count
      beginning: Works for the sample counts only
      progressing: Works for most counts
      proficient: Adding or removing a grade changes nothing else in the code
    - weight: 10
      description: Output
      preemerging: Nothing is printed
      beginning: Only the final number
      progressing: Averages and final, without labels
      proficient: Each category average and the final grade are printed with labels and two decimal places
    - weight: 10
      description: Tests
      preemerging: No tests
      beginning: One test
      progressing: Tests with no edge cases
      proficient: Tests for the equal average (including empty), the weighted average, and a whole-course example worked by hand
    - weight: 5
      description: Submitted On Time
      preemerging: The work was submitted after the deliverable closed
      beginning: The work was submitted more than a few days late
      progressing: The work was submitted late, within the grace period
      proficient: The work was pushed and submitted by the due date, with the commit time before the deadline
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
    - rtitle: "Lists and Dictionaries Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md"
  questions:
    - "What would you have had to rewrite if you had used one variable per grade?"
    - "Why do programmers test their own code against a trusted library?"

tags:
  - lists
  - functions
  - python

---

## Purpose

In this lab, you will use lists and functions so that a calculation works for any number of values. You will compute your course grade from the syllabus weights.

Read the [Lists and Dictionaries walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md) first. The help fades as you go: the first function is given, the second has a signature, and the program is goal-only.

## Background

The [grading table of our syllabus](../#grading) gives a weight to each part of the course. To find your grade, average each part (for example, your programming assignments), then take a weighted average of those averages. The average of $n$ scores is their sum divided by $n$. The weighted average multiplies each part's average by its weight (a 50% weight is 0.5), and adds the results. An equal-weight average is the same, with every weight equal to $1/n$.

## What to Do

Run every `python3`, `pytest`, `ruff`, and `pip` command in the course container from [Lab 2](Containers), with the `run` script: from a project folder, `run python3 ...`.


In your `cs173-labs` repository, make `arrays/grades` with `grades.py` and `test_grades.py`.

### Step 1: The equal average (given in full)

```python
def compute_equal_average(grades):
    """Return the average of a list of grades, or 0.0 if the list is empty."""
    if len(grades) == 0:
        return 0.0
    return sum(grades) / len(grades)
```

Type it in, and write its tests first: a normal list, and an empty list.

### Step 2: The weighted average (signature given)

```python
def compute_weighted_average(averages, weights):
    """Return the sum of each average times its weight, where the weights add up to 1."""
```

Loop over the positions of `averages`, and add `averages[i] * weights[i]` to a running total. Test `[90, 100]` with `[0.6, 0.4]`, which gives 94 (compare with `pytest.approx`).

### Step 3: Your grade (goal only)

Write a program that makes a list of grades for each part of the syllabus, finds each average with `compute_equal_average`, and combines them with `compute_weighted_average` and the syllabus weights. Print each average and the final grade, with labels. Then add a grade to one list, and check that nothing else has to change. **What would you have had to rewrite if you had used one variable per grade?**

### Step 4: Check with libraries (goal only)

Python's standard `statistics` module has `mean`, and `numpy` has `np.average(values, weights=weights)`. Do not use them to replace your functions (the point of the lab is to write them). Instead, add two tests that compare your answers to theirs on a list of grades. The course container already has `numpy` and `pytest`, so no install is needed. **Why do programmers test their own code against a trusted library?**

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `arrays/grades/grades.py`, `test_grades.py`, and `README.md` with the answers to the bolded questions and your program's output. No `.venv/` or `__pycache__/`.

## How It Is Graded

The rubric lists each function, your use of lists, and your tests, and the submission practices for every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `pytest` passes, and `ruff check .` reports nothing.
- [ ] The weights add up to 1 and match the syllabus.
- [ ] Adding a grade to a list changes only that list.
- [ ] Your answers agree with `statistics.mean` and `np.average`.
- [ ] `git status` is clean.
