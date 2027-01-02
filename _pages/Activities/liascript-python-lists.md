<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Lists, Grids, and Dictionaries in Python

Python's list is its everyday collection: a changeable, ordered row of values of any type. A dictionary looks up a value by a key. Together they hold most of what your programs need to remember. This walk-through covers both, plus a list of lists as a grid, and how to search and sort them.

**What you will be able to do**

- Make, index, slice, and change a list.
- Loop over a list, and build a new one with a comprehension.
- Use a list of lists as a grid.
- Make and use a dictionary, and count with one.
- Search a list, and sort it with `sorted` and a `key`.

> Every Python program on this page was run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: Lists

## Discuss

In Rust, an array had a fixed size and a `Vec` could grow. How might Python simplify this, and what might it cost you?

## Do

```python
scores = [88, 92, 75]
scores.append(100)
scores[0] = 90
print(scores, len(scores))
print(scores[1:3], scores[-1])
print(sum(scores) / len(scores))
print(max(scores), min(scores))
print(92 in scores)

for i, s in enumerate(scores):
    print(i, s)

squares = [n * n for n in range(1, 6)]
evens = [n for n in squares if n % 2 == 0]
print(squares, evens)
```

```
[90, 92, 75, 100] 4
[92, 75] 100
89.25
100 75
True
0 90
1 92
2 75
3 100
[1, 4, 9, 16, 25] [4, 16]
```

- Lists use `[ ]`, indexes from 0, and slices like strings. Unlike strings, you *can* assign to a position.
- `append` adds to the end. `len`, `sum`, `max`, and `min` work on any list of numbers.
- A *list comprehension* `[expr for x in items if test]` builds a new list in one line. It is a loop that collects.
- Two names for one list are *the same list*: `b = a` does not copy it. Use `b = a.copy()` for a copy. This is the most common list bug.

What does `[n for n in range(5) if n > 2]` give?

[( )] `[3, 4, 5]`
[(X)] `[3, 4]`
[( )] `[2, 3, 4]`

# Part 2: Grids (Lists of Lists)

## Do

```python
grid = [[0] * 4 for _ in range(3)]
grid[1][2] = 7
for row in grid:
    print(row)

total = 0
for r in range(len(grid)):
    for c in range(len(grid[r])):
        total += grid[r][c]
print(total)
```

```
[0, 0, 0, 0]
[0, 0, 7, 0]
[0, 0, 0, 0]
7
```

`grid[r][c]` is row `r`, column `c`. Make each row separately with a comprehension. The tempting `[[0] * 4] * 3` makes three names for **one** row, so changing one cell changes a whole column.

# Part 3: Dictionaries

## Do

```python
ages = {"Ada": 36, "Alan": 41}
ages["Grace"] = 85
print(ages["Ada"], len(ages))
print("Alan" in ages, "Bob" in ages)
print(ages.get("Bob", 0))

for name, age in ages.items():
    print(name, age)

counts = {}
for ch in "banana":
    counts[ch] = counts.get(ch, 0) + 1
print(counts)
```

```
36 3
True False
0
Ada 36
Alan 41
Grace 85
{'b': 1, 'a': 3, 'n': 2}
```

A dictionary maps **keys** to **values**, and looking up a key is fast no matter how many entries there are. `d.get(key, default)` returns the default when the key is missing, instead of an error. The counting pattern at the end (`counts[ch] = counts.get(ch, 0) + 1`) is worth memorizing.

What does `{"a": 1}["b"]` do?

[( )] Gives `None`
[(X)] Raises a `KeyError`

# Part 4: Searching and Sorting

## Do

```python
def linear_search(items, target):
    """Return the index of target in items, or -1."""
    for i, item in enumerate(items):
        if item == target:
            return i
    return -1


def binary_search(sorted_items, target):
    """Return the index of target in a sorted list, or -1."""
    low, high = 0, len(sorted_items) - 1
    while low <= high:
        mid = (low + high) // 2
        if sorted_items[mid] == target:
            return mid
        elif sorted_items[mid] < target:
            low = mid + 1
        else:
            high = mid - 1
    return -1


data = [5, 2, 9, 1, 7]
print(linear_search(data, 9), linear_search(data, 4))
ordered = sorted(data)
print(ordered, data)
print(binary_search(ordered, 7))

students = [("Ada", 95), ("Grace", 88), ("Alan", 91)]
print(sorted(students, key=lambda s: s[1], reverse=True))
```

```
2 -1
[1, 2, 5, 7, 9] [5, 2, 9, 1, 7]
3
[('Ada', 95), ('Alan', 91), ('Grace', 88)]
```

- `sorted(items)` returns a new sorted list; `items.sort()` sorts in place.
- `key=` says what to sort by. `lambda s: s[1]` is a tiny nameless function: "given `s`, give back `s[1]`".
- Binary search needs a **sorted** list, and halves the search range each step, so a million items take about 20 steps. You will count the steps in the Searching and Sorting labs.


# Self-Check

Try these without running anything, then run them to check.

What is `[10, 20, 30, 40][1:3]`?

[( )] `[10, 20, 30]`
[(X)] `[20, 30]`
[( )] `[10, 20]`

After `a = [1, 2]`, `b = a`, `b.append(3)`, what is `a`?

[( )] `[1, 2]`
[(X)] `[1, 2, 3]`

How many steps does binary search need, at most, for a sorted list of 1,000 items?

[( )] About 1,000
[(X)] About 10
[( )] About 500
