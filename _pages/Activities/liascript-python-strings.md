<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-strings.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Strings and Iteration in Python

You met strings and loops in Rust. In Python they are shorter, and a string is easier to slice and search. This walk-through covers indexing, slicing, string methods, and loops over a string, using the DNA problems that you will meet in the assignment.

**What you will be able to do**

- Index and slice a string.
- Use string methods such as `upper`, `find`, `replace`, `split`, and `join`.
- Loop over a string with `for`, with `range`, and with `enumerate`.
- Build a new string by looping and accumulating.
- Write a function with a docstring and a test for each of these.

> Every Python program on this page was run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: Indexing and Slicing

## Discuss

In Rust, `s.len()` counted bytes, and you could not write `s[0]`. Python counts characters, and lets you index. What would you expect `"Ursinus"[0]` and `"Ursinus"[-1]` to be? What might a negative number mean?

## Do

```python
word = "Ursinus"
print(word[0], word[-1])
print(word[1:4])
print(word[:3], word[3:])
print(word[::-1])
print(len(word))
```

```
U s
rsi
Urs inus
sunisrU
7
```

- `word[i]` is the character at position `i`, starting from 0. A negative index counts from the end: `-1` is the last.
- `word[a:b]` is a *slice*: positions `a` up to, but not including, `b`. Leave out `a` to start at the beginning, and `b` to go to the end.
- `word[::-1]` steps backward, which reverses the string.
- A string cannot be changed in place. `word[0] = "u"` is an error; you make a new string instead.

What is `"computer"[2:5]`?

[( )] `omp`
[(X)] `mpu`
[( )] `mput`

# Part 2: String Methods

## Do

```python
s = "  Hello, Ursinus!  "
print(s.strip())
print(s.upper())
print("Ursinus" in s)
print(s.find("Ursinus"), s.find("Temple"))
print(s.replace("Hello", "Welcome").strip())
print("a,b,c".split(","))
print("-".join(["x", "y", "z"]))
print("apple" < "banana", "apple" == "Apple")
```

```
Hello, Ursinus!
  HELLO, URSINUS!  
True
9 -1
Welcome, Ursinus!
['a', 'b', 'c']
x-y-z
True False
```

`find` returns `-1` when the text is not there (Rust gave you `None`). `split` breaks a string into a list, and `join` puts a list back together. Strings are compared in dictionary order, with capitals before lowercase letters.

# Part 3: Looping Over a String

## Discuss

You want to count the `A`s in a DNA string, and to complement it (A with T, C with G). In Rust, you wrote `for c in s.chars()`. How much of that do you expect to change?

## Do

```python
dna = "ACCGT"
count_a = 0
for base in dna:
    if base == "A":
        count_a += 1
print(count_a)

for i in range(len(dna)):
    print(i, dna[i])

for i, base in enumerate(dna):
    print(i, base, end="  ")
print()
```

```
1
0 A
1 C
2 C
3 G
4 T
0 A  1 C  2 C  3 G  4 T  
```

Use `for base in dna` when you only need the characters, `range(len(dna))` when you need the position, and `enumerate` when you need both.

# Part 4: Building a String

## Do

You can build a new string by starting with an empty one, and adding to it in a loop. Here are the complement and the reverse of a DNA string:

```python
def complement(dna):
    """Return the complement of a DNA string: A with T, C with G."""
    pairs = {"A": "T", "T": "A", "C": "G", "G": "C"}
    result = ""
    for base in dna:
        result += pairs[base]
    return result


def antisense(sense):
    """Return the reversed complement of a DNA string."""
    return complement(sense)[::-1]


def contains_antisense(chain, sense):
    """Return True if the antisense of `sense` appears in `chain`."""
    return antisense(sense) in chain


print(complement("ACTG"))
print(antisense("ACAT"))
print(contains_antisense("ACATGCTATGTA", "ACAT"))
```

```
TGAC
ATGT
True
```

The `pairs` in curly braces is a *dictionary*, which looks up one thing by another. You will study dictionaries in a later walk-through; here, read it as "A goes to T". `in` between two strings asks "does the left appear inside the right?".

A test for the code above uses plain `assert`:

```python
def complement(dna):
    pairs = {"A": "T", "T": "A", "C": "G", "G": "C"}
    return "".join(pairs[b] for b in dna)


def test_complement():
    assert complement("ACTG") == "TGAC"


def test_complement_of_empty_is_empty():
    assert complement("") == ""
```

The second version builds the result in one line. It is fine to write the loop version first, and shorten it once the tests pass.

# Part 5: Percent Difference

## Do

Compare two strings character by character; extra length counts as differences:

```python
def percent_difference(a, b):
    """Return the fraction of positions where a and b differ, with extra length counted as differences."""
    longest = max(len(a), len(b))
    if longest == 0:
        return 0.0
    differences = abs(len(a) - len(b))
    for i in range(min(len(a), len(b))):
        if a[i] != b[i]:
            differences += 1
    return differences / longest


print(percent_difference("ACCG", "ACTG"))
print(percent_difference("ACCG", "ACCGT"))
```

```
0.25
0.2
```

Notice the early `return 0.0` for two empty strings: it avoids dividing by zero. What would `percent_difference("", "AC")` give?

[( )] 0
[(X)] 1.0
[( )] an error

Write a function `insert(chain, sub, position)` that returns `chain` with `sub` placed at `position` (use slices, and `insert("ACCG", "TT", 2)` is `"ACTTCG"`), and a test for it.
