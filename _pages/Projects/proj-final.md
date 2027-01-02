---
layout: assignment
permalink: /Projects/Final
title: "CS173: Intro to Computer Science - Final Project"

info:
  coursenum: CS173
  points: 100
  purpose: "To put the course together in a team project with records, files, libraries, tests, version control, and a container."
  goals:
    - To demonstrate the fundamental concepts of programming in a unified project
    - To work as a member of a small group with version control
    - To present your work to an audience
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: Plan and team roles
        one: No plan or team yet
        two: 'A plan with gaps: names or roles missing, or no timeline'
        three: The approved proposal names every member and their responsibilities, and the plan says what you will build and when
      - description: Working start
        one: Nothing runs yet
        two: Part of the program runs, or it runs only on the simplest case
        three: The core of the program runs on a simple case, and you can show it
      - description: Input file and libraries
        one: No input file or libraries yet
        two: A file is present but not read, or a library is imported but not used
        three: The program reads a text, CSV or JSON file, and at least one standard library module and one pip package are used
      - description: Tests and container started
        one: No tests or Dockerfile yet
        two: A Dockerfile or a few tests exist, but not both, or they do not run
        three: pytest tests exist for what you have written, and the Dockerfile builds and runs them
      - description: Questions for feedback
        one: No questions or notes
        two: A question or blocker is described, but not what you tried
        three: Specific questions about what is hard, with what you already tried
      - description: Submitted on time
        one: Submitted two or more days late, or not at all.
        two: Submitted up to one day late.
        three: Submitted on or before the due date and time.
      - description: Documentation, files and naming
        one: The README is missing, files are cluttered, or names are unclear
        two: A README and clear names exist, with one gap or one stray item
        three: The README says what works so far and how to run it, files are organized, and names follow one convention
  rubric:
    - weight: 7
      description: Matches the Approved Proposal
      preemerging: No approved proposal
      beginning: Little relation to the proposal
      progressing: Mostly consistent, with undocumented changes
      proficient: The project matches the approved proposal, and the README names every change and why
    - weight: 9
      description: Records and Functions
      preemerging: No structure
      beginning: Code in one long script
      progressing: Functions, but no record type
      proficient: At least one dataclass and several small functions with docstrings, and a main that only organizes the work
    - weight: 7
      description: Input File
      preemerging: No input file
      beginning: A file exists but is not read
      progressing: A file is read, with no error handling
      proficient: The program reads a text, CSV, or JSON file to set up its data, with a clear message when it is missing
    - weight: 7
      description: Use of Libraries
      preemerging: Only built-ins
      beginning: A library is imported and not used
      progressing: A library is used, but not listed
      proficient: At least one standard library module and one pip package, both used and listed in requirements.txt
    - weight: 9
      description: Tests
      preemerging: No tests
      beginning: One test
      progressing: Tests for some functions
      proficient: pytest tests for the record and every function except main, including edge cases, and they pass
    - weight: 7
      description: Container
      preemerging: No Dockerfile
      beginning: A Dockerfile that does not build
      progressing: Builds, but does not run the tests
      proficient: docker build then docker run runs the tests (or the program) in a clean container, and the README says how
    - weight: 7
      description: Version Control
      preemerging: One commit
      beginning: Few commits from one member
      progressing: Commits from everyone, with unclear messages
      proficient: Every member has several meaningful commits, with clear messages, and the history shows the work
    - weight: 9
      description: "Presentation. If you present virtually, your overall project grade cannot exceed a B. If you do not present, it cannot exceed a C."
      preemerging: No presentation
      beginning: One member speaks
      progressing: Everyone speaks, but the demo fails
      proficient: Every member has a speaking role, the live demo runs, and the talk says the problem, the design, and what you learned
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
    - weight: 4
      description: Organization and Naming
      preemerging: Files and folders are named so that their purpose cannot be told
      beginning: Names are inconsistent, or files are in the wrong folders
      progressing: Names are clear, with a few that depart from the conventions in the instructions
      proficient: Files, folders, functions and variables are named as the instructions direct and by Python conventions, and the repository is easy to navigate
    - weight: 4
      description: Code Style
      preemerging: The code is not formatted and departs significantly from the style guide
      beginning: The code is only partly formatted
      progressing: The code is formatted with ruff, with minor departures
      proficient: The code is formatted with ruff, has no compiler or linter warnings, and follows the course style guide
    - weight: 10
      description: Use of First Draft Feedback
      preemerging: No sign that the first-draft feedback was read, and the revision does not mention it
      beginning: The feedback is mentioned, but the revision changes little
      progressing: The revision changes things in response to the feedback, and a short note says what changed and why
      proficient: The revision responds to the feedback throughout, and a short reflection says what changed, what did not, and why
  readings:
  questions:

tags:
  - project
  - python

---

## Purpose

In this project, you will put the course together: a Python program of your choosing, built by a small team with version control, tests, libraries, and a container, and presented live to the class.

## What to Do

You will propose a topic of your choosing and a group of 2 or 3 members. The instructor must approve the project before you begin, but the topic is up to you. Multidisciplinary projects with a broader impact are encouraged, and you may talk with someone outside the department for context (this person does not write code).

Your project must have:

- A `main()` that organizes the work, and **at least one dataclass** for your data, with functions that use it. (In CS174, you will make these into full classes in Java and C++.)
- **Input from a file** that sets up some of your data (text, CSV, or JSON).
- **At least one standard library module and one pip package**, listed in `requirements.txt`.
- **pytest tests** for everything except `main()`.
- A **`Dockerfile`** that builds an image and runs your tests, so that anyone can check your work.
- A **shared GitHub repository**, where each member makes meaningful commits.
- A **live presentation** in which every member speaks.

### Group formation and proposal (10 points)

Write a text document with the names of all members, a summary of the project, and what each member will do. **Each member** emails the identical document to the instructor. The instructor replies to the whole group when it is approved, and names the members; if members are added or removed, the instructor says so. Students who do not submit a proposal within 3 days of the hand-out date will be assigned to a group, and receive no credit for the proposal.

If a member does not do their part, the others email that member the specific tasks and a deadline to reply (copying the instructor). If there is no reply within 2 days, tell the instructor, who may reorganize the teams.

### First Draft (21 Points)

Push what you have by the first draft due date: the plan and team roles, a working start that runs, the input file your program reads, and the tests and Dockerfile you have written so far. Write a short README that says what works and what is left. The instructor returns feedback on the first-draft rubric above; use it in the final version.

### A sample layout

```
myproject/
  README.md
  requirements.txt
  Dockerfile
  .gitignore
  data/input.csv
  myproject/
    __init__.py
    records.py
    main.py
  tests/
    test_records.py
```

A starting `Dockerfile` (read it, and ask for help if any line is unclear). The `pip install` here runs when the image is built, so it stays in the image. That is different from a `pip install` you run inside the throwaway course container, which is gone when the container exits:

```
FROM python:3.12-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install -r requirements.txt
COPY . .
CMD ["python", "-m", "pytest", "-q"]
```

Build it with `docker build -t myproject .` and run it with `docker run --rm myproject`.

## What to Turn In

One submission for the whole team, listing every member (2 or 3), by a link to your repository that the instructor can open (not private). It must contain the code, the input file, the tests, `requirements.txt`, the `Dockerfile`, a `.gitignore` (no `.venv/`, `__pycache__/`, or data you may not share), and a `README.md` that says what the project does, how to run it and its tests, which libraries it uses and why, and what each member did. Slides are not graded; if you use them, add a PDF. The proposal is a separate, earlier deliverable.

## How It Is Graded

The rubric lists each requirement above, and the submission practices for every project: on time, all files, nothing extraneous, documented, named, and organized. Each member also receives individual credit for their contribution, as shown in the commit history and in the presentation.

## Self-Check

- [ ] `docker build` and `docker run --rm` work from a fresh clone.
- [ ] `ruff check .` and `pytest` pass.
- [ ] Every member has commits, and every member speaks.
- [ ] The README says how to run everything, and what each member did.
