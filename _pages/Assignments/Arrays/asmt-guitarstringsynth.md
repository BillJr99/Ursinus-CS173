---
layout: assignment
permalink: /Assignments/GuitarStringSynth
title: "CS173: Intro to Computer Science - Guitar String Synthesis"

info:
  coursenum: CS173
  points: 100
  purpose: "To use lists and a deque to make a plucked-string sound, and to write it as a WAV file."
  goals:
    - To store collections of values in lists
    - To write loops that update a collection
    - To test numeric and random code with fixed seeds
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Working start"
        one: "Little or no code runs yet."
        two: "Part of the program runs, or it runs only on the simplest case."
        three: "The core of the program runs on a simple case, and you can show it."
      - description: "Questions for feedback"
        one: "No questions or notes."
        two: "A question or a blocker is described, but not what you tried."
        three: "Specific questions about what is hard, with what you already tried."
      - description: "Submitted on time"
        one: "Submitted two or more days late, or not at all."
        two: "Submitted up to one day late."
        three: "Submitted on or before the due date and time."
      - description: "Documentation"
        one: "No comments or notes about what the code does"
        two: "Some comments or a short note, but not how to run it"
        three: "Comments explain the main steps and a short note says how to run it"
      - description: "Files and organization"
        one: "Files are missing or the project does not open"
        two: "The project opens, but there are extra files or an unclear layout"
        three: "The project opens, has only the files needed, and is laid out clearly"
      - description: "Naming"
        one: "Your names ignore what the assignment specifies or are mostly single letters."
        two: "Some of your required names are right, but your other names are unclear or inconsistent."
        three: "Your required names (the required file and method names) are right, and your other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 10
      description: get_period
      preemerging: No function
      beginning: A number is returned, but not from the formula
      progressing: The formula is right, with no rounding
      proficient: get_period(half_step) is 44100 / (440 * 2 ** (half_step / 12)), rounded, so 0 gives 100, 2 gives 89, and -2 gives 113
    - weight: 10
      description: random_samples
      preemerging: No function
      beginning: Wrong number of values
      progressing: Right number, with some outside -0.5 to 0.5
      proficient: random_samples(count, rng) returns count values from -0.5 to 0.5, drawn from the generator passed in
    - weight: 10
      description: Ring Buffer
      preemerging: No buffer
      beginning: A list is used, and the front removal is wrong
      progressing: A deque is used, with the first and next samples mixed up
      proficient: A deque starts as the random samples; each step removes the front sample and appends the new one at the back
    - weight: 5
      description: Use of First Draft Feedback
      preemerging: The final draft leaves the issues raised in the feedback unchanged
      beginning: You started a revision, but the main issue remains
      progressing: You addressed the main issue, but some feedback still applies
      proficient: Your revisions address the feedback on your first draft
    - weight: 15
      description: Karplus-Strong Update
      preemerging: No update
      beginning: The average is taken, with no decay
      progressing: Decay is applied to the wrong two samples
      proficient: Each new sample is decay times the average of the removed sample and the new front sample, with decay 0.996
    - weight: 10
      description: pluck
      preemerging: No audio
      beginning: The wrong length
      progressing: The right length, but the note does not fade
      proficient: pluck(half_step, seconds) returns seconds * 44100 samples that fade, and a seed makes it repeatable
    - weight: 5
      description: WAV File
      preemerging: No file
      beginning: A file that does not play
      progressing: Plays, with the wrong rate or channels
      proficient: A 16-bit, mono, 44,100 Hz file is written with the wave module
    - weight: 5
      description: Song and README
      preemerging: No song
      beginning: One note
      progressing: Several notes, with no explanation
      proficient: A song of at least four notes is saved, and the README names the half steps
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
    - rtitle: "Lists and Dictionaries Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md"
  questions:
    - "Why is a deque better than a list for the ring?"
    - "Why do the high frequencies fade first?"

tags:
  - lists
  - audio
  - python

---

## Purpose

In this assignment, you will use a list, a `deque`, and loops to make a plucked-string sound \[[^1], [^2]\]. The sound is built from random noise, and a simple averaging rule turns the noise into a note.

Read the [Lists and Dictionaries walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md) first. The help fades as you go: Part 1 gives the formula, Part 2 gives the signature, and Parts 3 and 4 give only the goal.

## Background

A computer stores sound as a list of *samples*, numbers for the air pressure at each instant. Audio is often sampled 44,100 times a second (`FS = 44100`), so one second is a list of 44,100 numbers. A sound that repeats a pattern is heard as a pitch. The number of samples in one repeat is its *period*, and a shorter period is a higher pitch. You made pitches from sine waves in the audio synthesis assignment.

## What to Do

Run every `python3`, `pytest`, `ruff`, and `pip` command in the course container from [Lab 2](Containers), with the `run` script: from a project folder, `run python3 ...`.


In your `cs173-labs` repository, make `arrays/guitar` with `guitar.py` and `test_guitar.py`. The course container already has `numpy`, `matplotlib`, `pytest` and `ruff`. A `pip install` you run inside the container is gone when the container exits, because the container is thrown away, so use the image's own tools. Write each test before its function. The libraries `numpy` (arrays of numbers) and `matplotlib` (plots) are the same tools that scientists and engineers use for sound and data; the standard `random`, `wave`, and `collections` modules are already in Python.

### Part 1: The period (formula given)

A concert A repeats 440 times a second, so its period is 44100 / 440, about 100 samples. A note `h` halfsteps from concert A (positive is higher) has the period

<span>\\(T = \frac{FS}{440 \times 2^{h/12}}\\)</span>

A B (2 halfsteps up) has `T` of about 89.29, and a G (2 halfsteps down) about 112.5. Write `get_period(half_step)` and round it with Python's `round`. Test 0 (100), 2 (89), and -2 (113).

### Part 2: Random samples (signature given)

```python
def random_samples(count, rng):
    """Return a list of count random numbers between -0.5 and 0.5."""
```

`rng` is a `random.Random` object, so that a test can give it a seed. Use its `uniform(-0.5, 0.5)` method. Test the length and the range.

### Part 3: A plucked string (goal only)

The Karplus-Strong algorithm turns noise into a string sound. Keep a ring of `get_period(half_step)` random samples. For each output sample:

1. Remove the front sample from the ring, and output it.
2. Compute `0.996` times the average of that sample and the new front sample.
3. Add the result to the back of the ring.

Averaging neighbors smooths the noise, and `0.996` makes the sound fade. Use a `collections.deque` for the ring, because `popleft()` and `append()` are fast. Write `pluck(half_step, seconds, decay=0.996, seed=None)` that returns `seconds * 44100` samples as a `numpy` array (`np.array(your_list)`). Test the length, that the end is quieter than the start, and that with `decay=1.0` the signal repeats about every period.

### Part 4: Save a song (goal only)

Write `save_wav(path, samples)` with the standard `wave` module: one channel, 2 bytes per sample, 44,100 frames per second. Turn the samples into 16-bit integers with `(np.clip(samples, -1, 1) * 32767).astype("<i2")`, and write `data.tobytes()` with `writeframes`. Join at least four plucked notes with `np.concatenate`, save them as `song.wav`, and list your half steps in the README. Then play it!

### Part 5: Plot it (goal only)

Use `matplotlib` to plot the first 500 samples of a note, and then the last 500 samples. Save the plot as `wave.png` with `plt.savefig`. In your README, say what you see, and relate it to the period you computed in Part 1. (`matplotlib.use("Agg")` lets this work without a screen.)

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `arrays/guitar/guitar.py`, `test_guitar.py`, `song.wav` (under 1 MB), `wave.png`, `requirements.txt` (from `pip freeze`), and `README.md` with your answers to the questions below. No `.venv/` or `__pycache__/`.

**First draft:** a plan and a working start (see the scoring guide above) are due on the first draft date.

## How It Is Graded

The rubric lists each function and the sound, and the submission practices for every assignment: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `pytest` passes, and `ruff check .` reports nothing.
- [ ] `song.wav` plays and sounds like plucked notes that fade.
- [ ] `wave.png` shows the repeating shape and the fading, and `requirements.txt` lists `numpy` and `matplotlib`.
- [ ] The ring is a `deque`, and you can say why.
- [ ] `git status` is clean.

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/) and adapted from a Java version.
[^2]: Karplus, K. and Strong, A. 1983. Digital Synthesis of Plucked-String and Drum Timbres. Computer Music Journal 7, 2, 43-55.
