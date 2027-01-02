<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-records.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Records and Data Types: The Road to CS174

So far, a flower measurement could be four loose numbers. That works until you have 150 flowers, and then you want *one thing* that holds all four numbers and its species, with a name. A *record* groups related values. Python's `dataclass` makes a record in a few lines. In CS174, you will meet the full idea, *objects* that bundle data and the functions that use it, in Java and C++. This walk-through is your first step toward it.

**What you will be able to do**

- Make a record with `@dataclass`, and read and change its fields.
- Put records in a list, and search, filter, and sort them by a field.
- Write a function that takes a record and returns a result.
- Say what a record gives you that four loose variables do not.

> Every Python program on this page was run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: Loose Variables Do Not Scale

## Discuss

You store a flower as `sl = 5.1`, `sw = 3.5`, `pl = 1.4`, `pw = 0.2`, and `species = "setosa"`. Now you want a second flower, and a function that compares them. What would the function's parameter list look like? What goes wrong if you pass the values in the wrong order?

## Do

```python
from dataclasses import dataclass


@dataclass
class Flower:
    sepal_length: float
    sepal_width: float
    petal_length: float
    petal_width: float
    species: str


f = Flower(5.1, 3.5, 1.4, 0.2, "setosa")
print(f)
print(f.petal_length)
f.species = "Iris setosa"
print(f.species)
print(f == Flower(5.1, 3.5, 1.4, 0.2, "Iris setosa"))
```

```
Flower(sepal_length=5.1, sepal_width=3.5, petal_length=1.4, petal_width=0.2, species='setosa')
1.4
Iris setosa
True
```

- `@dataclass` above a `class` makes a record. List the fields, each with a name and a type.
- `Flower(5.1, 3.5, 1.4, 0.2, "setosa")` makes one. You can also name the arguments: `Flower(sepal_length=5.1, ...)`, which is clearer.
- `f.petal_length` reads a field, and `f.species = ...` changes it.
- Printing and `==` come for free.
- The types after the colons are notes for readers and tools. Python does not enforce them. In Java and C++ in CS174, the compiler does, like Rust did here.

Which is clearer, `compare(a, b)` or `compare(5.1, 3.5, 1.4, 0.2, 4.9, 3.0, 1.4, 0.2)`?

[( )] The second
[(X)] The first

# Part 2: Lists of Records

## Do

```python
from dataclasses import dataclass


@dataclass
class Flower:
    petal_length: float
    species: str


flowers = [
    Flower(1.4, "setosa"),
    Flower(4.7, "versicolor"),
    Flower(1.3, "setosa"),
    Flower(6.0, "virginica"),
]

setosas = [f for f in flowers if f.species == "setosa"]
print(len(setosas))

longest = max(flowers, key=lambda f: f.petal_length)
print(longest.species)

by_length = sorted(flowers, key=lambda f: f.petal_length)
print([f.petal_length for f in by_length])

lengths = [f.petal_length for f in setosas]
print(sum(lengths) / len(lengths))
```

```
2
virginica
[1.3, 1.4, 4.7, 6.0]
1.35
```

The patterns from the lists walk-through work on records, with `f.field` where the numbers were. `key=lambda f: f.petal_length` says "sort by this field". This is why records matter: your code says what it means (`f.petal_length`) and not where something is (`row[2]`).

# Part 3: Functions on Records

## Do

A function takes a record, and may return a record. Here is the distance between two flowers, which the Iris assignment uses:

```python
import math
from dataclasses import dataclass


@dataclass
class Point:
    x: float
    y: float


def distance(a, b):
    """Return the straight-line distance between points a and b."""
    return math.sqrt((a.x - b.x) ** 2 + (a.y - b.y) ** 2)


def nearest(target, points):
    """Return the point in points that is closest to target."""
    best = points[0]
    for p in points:
        if distance(target, p) < distance(target, best):
            best = p
    return best


home = Point(0, 0)
places = [Point(3, 4), Point(1, 1), Point(-6, 8)]
print(distance(home, places[0]))
print(nearest(home, places))
```

```
5.0
Point(x=1, y=1)
```

`nearest` is the same "keep the best so far" loop that you used to find the darkest character in the ASCII art assignment, now working on records.

# Part 4: Where This Goes (CS174)

A record holds data. In CS174, you will attach the *functions that use the data* to the same bundle, and call them with a dot, as `p.distance_to(q)`. That bundle is an *object*, the idea that organizes large programs in Java and C++. Two ideas from this course carry straight over:

- **Naming and grouping.** A good record is a noun in your program (`Flower`, `Point`) with fields that you can say out loud.
- **Testing.** An object's functions are tested the same way as the functions you have tested all term.

Make a `Student` record with a name and a list of grades, a function `average(student)`, and a test for it.
