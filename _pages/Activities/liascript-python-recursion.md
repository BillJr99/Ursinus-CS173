<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-recursion.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Recursion in Python

Some problems contain a smaller copy of themselves. To add up a list, you can add the first item to the sum of the rest. A function that solves a problem by calling itself on a smaller piece is *recursive*. This walk-through teaches the two parts that every recursive function needs, and how to test them.

**What you will be able to do**

- Name the base case and the recursive case of a function.
- Write a recursive function for a list, a string, and a number.
- Trace a recursive call by hand.
- Say what happens when the base case is missing.

> Every Python program on this page was run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: A Function That Calls Itself

## Discuss

You have a stack of 5 plates, and you want to know how many there are, but you can only look at the top plate and the stack under it. How could you count with only that move: take one plate off, and ask someone to count the rest?

## Do

```python
def count_down(n):
    """Print n, n-1, ... 1, then Liftoff!."""
    if n == 0:
        print("Liftoff!")
    else:
        print(n)
        count_down(n - 1)


count_down(3)
```

```
3
2
1
Liftoff!
```

Every recursive function has two parts:

1. The **base case**: an input so small that you answer directly (`n == 0`). Without it, the function calls itself forever and Python stops it with a `RecursionError`.
2. The **recursive case**: solve a slightly smaller problem with a call to yourself (`count_down(n - 1)`), and use its answer.

Each call must move closer to the base case.

# Part 2: Returning an Answer

## Do

```python
def factorial(n):
    """Return n * (n-1) * ... * 1."""
    if n <= 1:
        return 1
    return n * factorial(n - 1)


def total(items):
    """Return the sum of a list."""
    if len(items) == 0:
        return 0
    return items[0] + total(items[1:])


def reverse(text):
    """Return text backward."""
    if len(text) <= 1:
        return text
    return reverse(text[1:]) + text[0]


print(factorial(5))
print(total([4, 8, 15]))
print(reverse("Ursinus"))
```

```
120
27
sunisrU
```

Trace `factorial(3)` by hand:

```
factorial(3) = 3 * factorial(2)
             = 3 * (2 * factorial(1))
             = 3 * (2 * 1)
             = 6
```

The calls go down to the base case, then the answers come back up and multiply. In each example, the base case is the *empty* or *smallest* input, and the recursive case uses a smaller piece (`items[1:]`, `text[1:]`, `n - 1`).

What is missing from this function, and what happens when you call it?

```python
def bad(n):
    return n + bad(n - 1)
```

[( )] The recursive case; it returns at once
[(X)] A base case; it calls itself until Python raises `RecursionError`

# Part 3: Recursion for Searching

## Do

Binary search is recursive in nature: look in the middle, and then search the half that could contain the target.

```python
def binary_search(items, target, low, high):
    """Return the index of target in the sorted items between low and high, or -1."""
    if low > high:
        return -1
    mid = (low + high) // 2
    if items[mid] == target:
        return mid
    if items[mid] < target:
        return binary_search(items, target, mid + 1, high)
    return binary_search(items, target, low, mid - 1)


data = [1, 3, 5, 7, 9, 11]
print(binary_search(data, 7, 0, len(data) - 1))
print(binary_search(data, 4, 0, len(data) - 1))
```

```
3
-1
```

The base cases are "the range is empty" and "found it". Each recursive call has half the range, so the search finishes in about log base 2 of n steps. Loops can do everything that recursion can, and the reverse; choose the one that makes the problem easier to read. Recursion is a good fit for problems that contain smaller copies of themselves, such as folders inside folders.

Write a recursive `power(base, n)` that returns `base ** n` for whole `n >= 0`, with tests for `n = 0`, `n = 1`, and `n = 5`.
