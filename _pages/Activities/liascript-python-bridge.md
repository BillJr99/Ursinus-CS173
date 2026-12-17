<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-bridge.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# From Rust to Python

You know one language. Learning a second one is faster than the first, because the *ideas* carry over: types, variables, conditionals, loops, functions, strings. Only the spelling changes. This walk-through puts the same programs side by side in Rust and in Python, so that you can see what stayed and what moved. It also shows two tools that Python programmers use every day: a *virtual environment* for packages, and a *linter* that checks your style.

**What you will be able to do**

- Translate a short Rust program into Python, and the reverse.
- Explain what Python does differently: indentation, no declared types, no compile step.
- Make a virtual environment, and install a package with `pip`.
- Check your code's style with `ruff`, and read its messages.

> Every Python program on this page was run in a fresh Python container before it was published. Run a program with `python3 file.py`.

# Part 1: The Same Program Twice

## Discuss

Here is a Rust program that you could write by now. Before you look at the Python version, say how you think it would change: what would you drop, and what would you have to add?

```rust
fn main() {
    let name = "Ada";
    let mut total = 0;
    for i in 1..=10 {
        total += i;
    }
    println!("{} says the total is {}", name, total);
}
```

## Do

```python
name = "Ada"
total = 0
for i in range(1, 11):
    total += i
print(f"{name} says the total is {total}")
```

```
Ada says the total is 55
```

What changed:

- **No `fn main`.** A Python file runs from the top.
- **No `let`, no `mut`, and no types.** You make a variable by assigning to it, and every variable can be changed. Python checks types *while the program runs*, not before. (You can write them, as `total: int = 0`, as notes to yourself and to tools.)
- **Indentation is the syntax.** Rust uses `{ }` to group lines; Python uses a colon `:` and the *indentation* (four spaces) of the lines below it. Lines that are indented the same belong together.
- **`range(1, 11)`** stops *before* 11, like Rust's `1..11`. There is no `..=`.
- **`print(f"...{x}...")`** is Python's `println!`. The `f` before the quote makes an *f-string*, where `{x}` is replaced by the value.
- **No semicolons.**

What does `range(3)` give?

[( )] 1, 2, 3
[(X)] 0, 1, 2
[( )] 0, 1, 2, 3

# Part 2: Types, Operators, and Division

## Do

```python
print(7 / 2)
print(7 // 2)
print(7 % 2)
print(2 ** 10)
print(type(7), type(7.0), type("7"), type(True))
print(10 ** 30)
print(0.1 + 0.2)
```

```
3.5
3
1
1024
<class 'int'> <class 'float'> <class 'str'> <class 'bool'>
1000000000000000000000000000000
0.30000000000000004
```

- `/` always gives a decimal in Python. Use `//` for whole-number division, which is what `/` did in Rust for integers.
- `**` is the power operator (Rust has `powi`).
- An `int` in Python has *no limit*: `10 ** 30` works. There is no overflow, and no `u8` or `i32`. Arithmetic on very large numbers is slower.
- `float` is the same 64-bit decimal as Rust's `f64`, so `0.1 + 0.2` still is not exactly `0.3`.
- Booleans are `True` and `False`, capitalized, and the logical operators are the words `and`, `or`, and `not`.

What is `17 // 5`?

[( )] 3.4
[(X)] 3
[( )] 2

# Part 3: Conditionals, Functions, and Loops

## Do

```python
def letter_grade(score):
    """Return the letter grade for a score from 0 to 100."""
    if score >= 90:
        return "A"
    elif score >= 80:
        return "B"
    else:
        return "F"


def count_down(start):
    while start > 0:
        print(start)
        start -= 1
    print("Liftoff!")


print(letter_grade(95), letter_grade(80), letter_grade(79))
count_down(3)
```

```
A B F
3
2
1
Liftoff!
```

| Rust | Python |
|-|-|
| `fn f(x: i32) -> i32 { ... }` | `def f(x):` followed by an indented body |
| `else if` | `elif` |
| `/// doc comment` | a *docstring*: a string in triple quotes as the first line of the function |
| `// comment` | `# comment` |
| `loop { ... break; }` | `while True:` and `break` |
| `for c in s.chars()` | `for c in s:` |
| `s.len()` | `len(s)` |
| `&&`, `||`, `!` | `and`, `or`, `not` |

Python has no `do` loop. What replaces `else if`?

[( )] `else if`
[(X)] `elif`

# Part 4: Tests Look Different Too

## Do

Python's standard test tool is `pytest`. A test is a function whose name starts with `test_`, and it uses plain `assert`. You saw this in the Docker testing lab.

```python
def letter_grade(score):
    if score >= 90:
        return "A"
    return "B"


def test_ninety_is_an_a():
    assert letter_grade(90) == "A"


def test_eighty_nine_is_a_b():
    assert letter_grade(89) == "B"
```

Save it as `test_grades.py` and run `pytest`. For decimals, use `pytest.approx` instead of a tolerance that you write yourself: `assert x == pytest.approx(0.3)`.

# Part 5: Packages and Virtual Environments

## Discuss

You will want code that other people wrote: for plots, for data, for tests. Each project may need a different version of the same package. If you install everything into one shared place, the versions fight. What would you want instead?

## Do

A *virtual environment* is a private folder of packages for one project:

```bash
$ python3 -m venv .venv
$ source .venv/bin/activate
(.venv) $ pip install pytest ruff
(.venv) $ pip list
(.venv) $ deactivate
```

- `python3 -m venv .venv` makes the folder `.venv`.
- `source .venv/bin/activate` turns it on (on Windows, `.venv\Scripts\activate`). The prompt shows `(.venv)` while it is on.
- `pip install NAME` installs a package into the active environment only.
- **Add `.venv/` to your `.gitignore`.** Never commit it. Instead, record what you need in a `requirements.txt` (`pip freeze > requirements.txt`), which other people install with `pip install -r requirements.txt`.

A Docker container gives you a whole private computer in the same spirit, but heavier. Which of these belongs in your repository?

[( )] `.venv/`
[(X)] `requirements.txt`

# Part 6: Style with PEP 8 and ruff

## Discuss

Why do teams agree on one code style? Think of reading a classmate's code with different spacing, names, and line lengths in every file. Python's agreed style is [PEP 8](https://peps.python.org/pep-0008/), and a *linter* checks it for you.

## Do

PEP 8 in brief:

- Four spaces per indent level. No tabs.
- Names: `snake_case` for functions and variables, `UPPER_CASE` for constants, `CamelCase` for classes.
- Lines of at most 79 characters (many teams use 88 or 100).
- Two blank lines between functions; spaces around operators (`x = a + b`).
- A docstring on every function.

`ruff` checks and fixes the style:

```bash
$ ruff check .
$ ruff format .
```

Here is a messy file named `messy.py`:

```
import os
def Add(a,b):
    return a+b
print(Add(1,2))
```

and what `ruff check --select E,F,N messy.py` says about it (abbreviated):

```
F401 `os` imported but unused
N802 Function name `Add` should be lowercase
```

`ruff format .` fixes the spacing (the blank lines and the commas) for you, and you fix the name yourself. In a code review, you read someone else's code and say what is hard to follow. The Code Review lab uses a checklist for this.
