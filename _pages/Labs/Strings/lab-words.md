---
layout: assignment
permalink: /Labs/Words
title: "CS173: Intro to Computer Science - Words with Classmates"

info:
  coursenum: CS173
  points: 100
  purpose: "To manipulate strings and files by building a word-guessing game, with tests."
  goals:
    - To manipulate String variables
    - To read a file one line at a time
    - To write functions that return strings, and test them
  rubric:
    - weight: 12
      description: Choosing a Secret Word
      preemerging: No secret word
      beginning: A word is chosen, but not from the file
      progressing: A word is read from the file, with words of the wrong length allowed
      proficient: The file is read one line at a time, a random 5-letter word is chosen, it is made upper case, and the length and file name are parameters
    - weight: 12
      description: check_guess Marks
      preemerging: check_guess does not exist
      beginning: It marks letters, ignoring position
      progressing: It is right for most inputs but misses one case
      proficient: Right place is capital, wrong place is lower case, absent is *, so check_guess("SIREN", "SAUCE") is "S**e*"
    - weight: 10
      description: Win Test
      preemerging: No win is detected
      beginning: A win is detected by an error-prone comparison
      progressing: A win is detected, but the loop does not stop early
      proficient: The game says when the guess equals the secret and stops early
    - weight: 10
      description: Game Loop in main
      preemerging: No loop
      beginning: A loop exists but the number of guesses is fixed in the middle of the code
      progressing: The loop works, with one limit as a bare number
      proficient: Up to 5 guesses (a variable), prints the marks after each, reveals the word on a loss, and the word length and guess count are variables
    - weight: 8
      description: Input Checking
      preemerging: No checks
      beginning: Wrong-length guesses crash the game
      progressing: Wrong-length guesses are rejected, but an empty line crashes
      proficient: Guesses of the wrong length, or with non-letters, are rejected with a message and do not use up a guess
    - weight: 8
      description: Unit Tests
      preemerging: No tests
      beginning: Tests for one case
      progressing: Tests for several cases, with no edge cases
      proficient: Tests for check_guess (all right, all wrong, mixed, repeated letters) and for the secret-word picker using a small file made in the test
    - weight: 10
      description: README
      preemerging: No README
      beginning: The README says what the program is
      progressing: The README says how to run it, but not the questions
      proficient: The README says how to run the game, where to put the word file, how to run the tests, and answers every bolded question
    - weight: 5
      description: Submitted On Time
      preemerging: The work was submitted after the deliverable closed
      beginning: The work was submitted more than a few days late
      progressing: The work was submitted late, within the grace period
      proficient: The work was pushed and submitted by the due date, with the commit time before the deadline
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
      progressing: Names are clear, with a few that depart from the convention used elsewhere in your project or from names the instructions give
      proficient: Files, folders, functions and variables use the names the instructions give, and any other names are clear and follow one reasonable convention of your choosing (Python conventions are a good choice but are not required), and the repository is easy to navigate
    - weight: 5
      description: Code Style
      preemerging: The code is not formatted and departs significantly from the style guide
      beginning: The code is only partly formatted
      progressing: The code is formatted with ruff, with minor departures
      proficient: The code is formatted with ruff, has no compiler or linter warnings, and follows the course style guide
  readings:
    - rtitle: "Python Strings Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-strings.md"
    - rtitle: "File I/O Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-files.md"
  questions:
    - "What does your function do for a guess with two of the same letter?"

tags:
  - strings
  - python
  - files

---

## Purpose

In this lab, you will manipulate strings by building a game we will call "Words with Classmates", based on the [Wordle](https://web.archive.org/web/20220610050539/https://www.powerlanguage.co.uk/wordle/) game. You will read a file, loop over the characters of two strings, and test what you write.

Read the [Python Strings walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-strings.md) and the [File I/O walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-files.md) first. This lab gives less help as it goes: Step 1 is given in full, Step 2 gives a signature and an example, and Step 3 gives goals.

## What to Do

In your `cs173-labs` repository, make a folder `strings/words`, with `words.py` and `test_words.py`. Download the [dictionary file](https://raw.githubusercontent.com/dwyl/english-words/master/words_alpha.txt) into the folder. Because it is large, add it to `.gitignore`, and say in your README where to download it.

### Step 1: Choose a secret word (given in full)

```python
import random


def pick_secret(path, length=5, seed=None):
    """Return a random word of the given length from the file at path, upper-cased."""
    rng = random.Random(seed)
    with open(path) as f:
        words = [w.strip().upper() for w in f if len(w.strip()) == length]
    return rng.choice(words)
```

Type it in and read it line by line. What does each part do? Passing a `seed` makes the choice repeatable for a test. Write a test that makes a small word file with `tmp_path` and checks that the word returned is in the file.

### Step 2: Compare a guess (signature and example)

```python
def check_guess(guess, secret):
    """Return the guess with right-place letters in capitals, wrong-place in lower case, and * for absent."""
```

For each letter in the guess: if it is the correct letter in the correct position, add it in upper case. If it is in the secret word but in a different position, add it in lower case. Otherwise, add an asterisk. If the secret is `SAUCE`, and the guess is `SIREN`, the result is `S**e*`: the `S` is right, there is no `I`, `R`, or `N` in `SAUCE`, and the `E` is in the word but in the wrong place. **What does your function do for a guess with two of the same letter?** Write the test that shows it.

### Step 3: The game (goal only)

Your goal: a `main` that picks a secret word, lets the player guess up to 5 times, prints the marks after each guess, says when they have won, and shows the secret word if they run out of guesses. The number of guesses and the length of the word must be variables or parameters, not numbers in the middle of your code. Reject a guess of the wrong length without using up a guess. Write the tests for every function other than `main`.

Extra credit (10%): print the marks in color (green, yellow, and gray), by looking up ANSI escape codes.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `strings/words/words.py`, `strings/words/test_words.py`, `strings/words/README.md`, and `.gitignore` (with the dictionary file and `.venv/` in it). The dictionary file is not committed. If you worked with a partner, each of you submits your own repository, and your README names your partner.

## How It Is Graded

The rubric counts each step and your tests, and the submission practices that apply to every lab: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `pytest` passes, and `ruff check .` reports nothing.
- [ ] `check_guess("SIREN", "SAUCE")` is `"S**e*"`.
- [ ] The game can be won, lost, and given a bad guess.
- [ ] The dictionary file is not in `git status`.
