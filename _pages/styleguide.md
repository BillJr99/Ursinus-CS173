---
layout: default-standard
permalink: /Style-Guide
title: "CS173: Intro to Computer Science - Style Guide"
tags:
  - style
  - guide


---

<h1 style="position:absolute;width:1px;height:1px;margin:-1px;padding:0;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap;border:0">{{ page.title }}</h1>

## Style Guide

Code is read many more times than it is written, mostly by other people and by you in three months. A consistent style makes code easier to read, and easier to review. This page lists the habits that we expect in Rust (weeks 0 to 9) and in Python (weeks 10 to 15). The tools check most of them for you, so run them before you turn anything in.

### Run the tools

| | Rust | Python |
|-|-|-|
| Format | `cargo fmt` | `ruff format .` |
| Check style and common mistakes | `cargo clippy` | `ruff check .` |
| Run your tests | `cargo test` | `pytest` |

If a tool reports something that you do not understand, read the message, and then ask. Do not silence a warning without knowing why it is there.

### Layout

- Indent by four spaces. Never use tabs.
- Keep lines under 88 characters.
- Put spaces around operators (`x = a + b`), and after commas.
- In Python, put two blank lines between functions. In Rust, put one.

### Names

- Functions and variables use `snake_case` (`average_grade`). Constants use `UPPER_CASE` (`SAMPLE_RATE`). Types use `CamelCase` (`Flower`).
- A name says what a value *is*: `grades` is better than `g`, and `count_vowels` is better than `process`. A one-letter name is fine for a short loop counter such as `i`.

### Documentation

- Every function has a documentation comment that says what it does and what it returns: `///` in Rust, and a docstring in triple quotes in Python. Say what a parameter means when it is not obvious (for example, its units, or that it must be positive).
- Use ordinary comments to say *why* you did something, not to repeat what the line already says.
- Every project has a `README.md` that says what the program does, how to run it, and how to run its tests.

### Structure

- Each function does one thing. If you need "and" to describe it, think about splitting it.
- Do not copy code. If you write the same lines twice, make a function.
- Give a number that has a meaning a name (`SAMPLE_RATE = 44100`), so that you can change it in one place.
- Keep `main` short: it reads input, calls your functions, and prints results.

### Tests

- Every function except `main` has tests, written before or alongside it.
- Test normal inputs, **edge cases** (empty, zero, one item, the largest allowed), and the inputs where your rules change.
- A test name says what it checks: `test_empty_list_returns_zero`.

### Repositories

- Commit often, with a message that says what changed and why (`Fix off-by-one in block_average`), not `update`.
- Keep generated files out of your repository with a `.gitignore`: `target/` in Rust, and `.venv/` and `__pycache__/` in Python.
- Never commit passwords, keys, or other secrets.
