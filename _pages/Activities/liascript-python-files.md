<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-files.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# File Input and Output in Python

A program that forgets everything when it ends is not very useful. Files let a program keep its results, and read data that other people made. This walk-through covers reading and writing text files, and reading a CSV (comma-separated values) file of data, such as the Iris dataset.

**What you will be able to do**

- Open a file with `with`, and close it automatically.
- Read a whole file, or one line at a time.
- Write and append to a file.
- Handle a missing file without crashing.
- Read a CSV file with the standard `csv` module.

> Every Python program on this page was run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: Writing and Reading Text

## Discuss

Where does a program look for `notes.txt` when you type `open("notes.txt")`? Think about the terminal: you are always *in* some folder. Which one?

## Do

```python
with open("notes.txt", "w") as f:
    f.write("first line\n")
    f.write("second line\n")

with open("notes.txt") as f:
    text = f.read()
print(repr(text))

with open("notes.txt") as f:
    for line in f:
        print(line.strip())

with open("notes.txt", "a") as f:
    f.write("third line\n")
with open("notes.txt") as f:
    print(len(f.readlines()))
```

```
'first line\nsecond line\n'
first line
second line
3
```

- `open(name, mode)`: mode `"r"` reads (the default), `"w"` writes (and **erases** what was there), and `"a"` appends.
- `with ... as f:` closes the file when the block ends, even if there was an error. Always use it.
- `f.read()` is the whole text. `for line in f` gives one line at a time, which also works for huge files. Each line ends with `\n`, so `strip()` it.
- `write` does not add a new line for you. You must write `\n`.

What does mode `"w"` do to a file that already exists?

[( )] Adds to the end
[(X)] Erases it first
[( )] Refuses to open it

# Part 2: When Things Go Wrong

## Do

If the file is not there, `open` raises `FileNotFoundError`. A `try` block lets you answer instead of crashing:

```python
def read_words(path):
    """Return the lines of the file at `path`, or an empty list if it is missing."""
    try:
        with open(path) as f:
            return [line.strip() for line in f]
    except FileNotFoundError:
        print(f"Could not find {path}")
        return []


print(read_words("does_not_exist.txt"))
```

```
Could not find does_not_exist.txt
[]
```

The `[... for line in f]` is a *list comprehension*: a short way to build a list from a loop. You will use it in the lists walk-through. Only catch the error that you expect (`FileNotFoundError`), so that real bugs still show up.

# Part 3: Picking a Random Word

## Do

The Words with Classmates lab picks a random 5-letter word from a dictionary file. The standard library has `random`:

```python
import random

with open("words.txt", "w") as f:
    f.write("apple\nsauce\nfig\nwatermelon\ncrane\n")

with open("words.txt") as f:
    five = [line.strip().upper() for line in f if len(line.strip()) == 5]
print(five)

random.seed(1)
print(random.choice(five) in five)
```

```
['APPLE', 'SAUCE', 'CRANE']
True
```

`random.seed(1)` makes the choice repeatable, which is useful for tests. Leave it out in the real game.

# Part 4: CSV Data

## Do

A CSV file has one record per line, with fields separated by commas. The first line is often a header of column names.

```python
import csv

with open("iris.csv", "w", newline="") as f:
    f.write("sepal_length,sepal_width,species\n")
    f.write("5.1,3.5,setosa\n")
    f.write("7.0,3.2,versicolor\n")
    f.write("5.0,3.4,setosa\n")

with open("iris.csv", newline="") as f:
    rows = list(csv.DictReader(f))

print(rows[0])
print(float(rows[1]["sepal_length"]) + 1)
setosa = [r for r in rows if r["species"] == "setosa"]
print(len(setosa))
```

```
{'sepal_length': '5.1', 'sepal_width': '3.5', 'species': 'setosa'}
8.0
2
```

`csv.DictReader` gives each row as a dictionary keyed by the header. Every value is a **string**, so convert with `float(...)` or `int(...)` before doing math. Use `newline=""` when you open CSV files, as the module's documentation asks.

Write a function `average(rows, column)` that returns the average of one numeric column, and a test that uses a small file made in the test with `tmp_path` (a pytest feature that gives you a throwaway folder).
