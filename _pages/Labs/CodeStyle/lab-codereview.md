---
layout: assignment
permalink: /Labs/CodeReview
title: "CS173: Intro to Computer Science - Code Review"

info:
  coursenum: CS173
  points: 100
  purpose: "To review a partner's code against a style checklist, and to improve your own code from a review."
  goals:
    - To read and critique code for style and clarity
    - To write specific, kind, and useful review comments
    - To use a linter and tests to check your work
  rubric:
    - weight: 10
      description: Review of Partner A
      preemerging: No review
      beginning: A short note
      progressing: Under a page, or fewer than three strengths or three improvements
      proficient: At least a page, with at least three specific strengths and three specific improvements, each naming a file and line
    - weight: 10
      description: Review of Partner B
      preemerging: No review
      beginning: A short note
      progressing: Under a page, or fewer than three strengths or three improvements
      proficient: At least a page, with at least three specific strengths and three specific improvements, each naming a file and line
    - weight: 10
      description: Checklist Coverage
      preemerging: None of the checklist
      beginning: Two topics
      progressing: Most topics, with one missing
      proficient: The reviews cover layout, naming, documentation, structure, tests, and use of libraries, using the checklist
    - weight: 10
      description: Tone and Actionability
      preemerging: Comments are unclear or unkind
      beginning: Comments are polite but vague
      progressing: Mostly specific, a few vague
      proficient: Every improvement says what to change and why, in a respectful tone, with an example of the better version
    - weight: 15
      description: Changes Made
      preemerging: No changes
      beginning: One change
      progressing: Some changes, with no mention of the others
      proficient: The suggestions were applied (or declined with a reason), each as its own commit that mentions the review
    - weight: 5
      description: Tools Run
      preemerging: No tools
      beginning: One tool
      progressing: Both tools, with output not included
      proficient: ruff check and pytest were run before and after, and the output is in the README
    - weight: 10
      description: Reflection
      preemerging: None
      beginning: One sentence
      progressing: A paragraph with no examples
      proficient: A paragraph that says what you learned from reviewing and from being reviewed, with an example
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
    - rtitle: "From Rust to Python Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-bridge.md"
  questions:
    - "What did you learn from reviewing someone else's code?"

tags:
  - style
  - review
  - python

---

## Purpose

Reading someone else's code is a different skill from writing your own, and it makes you better at both. In this lab, you will review the code of two partners, receive two reviews, and improve your code from them. You will practice the same kind of review that teams use every day on pull requests.

Read the [From Rust to Python walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-bridge.md) first (the style part), and [PEP 8](https://peps.python.org/pep-0008/).

## What to Do

Run every `python3`, `pytest`, `ruff`, and `pip` command in the course container from [Lab 2](Containers), with the `run` script: from a project folder, `../run python3 ...`.


Work in groups of three, so that each person reviews two others and is reviewed by two.

1. **Choose** one of your recent Python labs or assignments, with its tests, in your `cs173-labs` repository. Add your two partners as readers (or send them the link).
2. **Run the tools** on your own code first: `ruff check .` and `pytest`. Fix what they report, and save their output.
3. **Review** each partner's code. Open an *issue* or a *pull request comment* on their repository, or write a report file, with at least a page of comments each. Name the file and line for every comment.
4. **Revise** your own code using the two reviews you received. Make each change as a separate commit with a message that says which review comment it answers. If you decline a suggestion, say why.
5. **Reflect** in your README.

### The checklist

Use these topics. Find at least three things done well, and three to improve.

- **Layout:** consistent four-space indentation, lines under 88 characters, two blank lines between functions.
- **Naming:** `snake_case` names that say what a value is. A single letter is fine for a short loop counter such as `i`.
- **Documentation:** each function has a docstring that says its purpose and what it returns, and comments explain *why*, not just *what*.
- **Structure:** each function does one thing, there is no copied code, and the constants have names.
- **Tests:** every function except the one that runs the program has tests, including edge cases.
- **Libraries:** the standard library is used where it makes the code clearer, and `requirements.txt` lists any packages.

Good review comments are specific and kind: "In `average`, the name `x` does not say what it holds; `grades` would, and then the docstring could drop its first line", not "bad names".

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain the project you reviewed (with its tests), the two reviews that you wrote (as files, or links to the issues), the two reviews that you received, and `README.md` with the before and after output of `ruff check .` and `pytest`, a list of what you changed, and your reflection. Do not copy a partner's code into your repository.

## How It Is Graded

The rubric lists each review, the changes you made, and your reflection, and the submission practices for every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] Both reviews have at least three strengths and three improvements, with files and lines.
- [ ] Each change you made is its own commit, and its message names the review comment.
- [ ] `ruff check .` and `pytest` output is in the README.
- [ ] `git status` is clean.
