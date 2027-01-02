<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-strings.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Strings in Rust

Text is everywhere: names, messages, files, the web. In this walk-through, you will learn how Rust stores and works with text, including the escape characters that let a string hold quotes and line breaks.

**What you will be able to do**

- Tell `&str` and `String` apart, and say when to use each.
- Use string methods such as `len`, `to_uppercase`, `contains`, and `replace`.
- Build text with `format!` and `+`.
- Write escape characters like `\n`, `\t`, `\"`, and `\\`.
- Go through a string one character at a time.

> Every program on this page was compiled and run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published.

# Part 1: Two Kinds of Text

## Discuss

You saw in the encodings walk-through that a character is a number. A string is a *sequence* of them. What would you need to store a string in memory: the characters, and what else? (Think back to how a program knows where a string ends.)

## Do

```rust
fn main() {
    let literal: &str = "Ursinus";
    let mut owned: String = String::from("Ursinus");
    owned.push_str(" College");
    owned.push('!');

    println!("{}", literal);
    println!("{}", owned);
    println!("{} {}", literal.len(), owned.len());
}
```

```
Ursinus
Ursinus College!
7 16
```

- `&str` ("string slice") is text that you can read but not change. A literal in double quotes is a `&str`. It is the right type for a function parameter that only looks at text.
- `String` is text that you own and can grow. Make one with `String::from("...")` or `.to_string()`. Use `mut` to change it.
- `len()` counts *bytes*. For plain English text, that is the same as the number of characters; for text with accents or emoji, it is larger.

Which type can you add more text to?

[( )] `&str`
[(X)] `String` declared with `mut`

# Part 2: String Methods

## Do

A method is called with a dot after the value, like `owned.len()`. Here are the ones you will use most:

```rust
fn main() {
    let s = String::from("  Hello, Ursinus!  ");
    println!("[{}]", s.trim());
    println!("{}", s.to_uppercase());
    println!("{}", s.contains("Ursinus"));
    println!("{}", s.replace("Hello", "Welcome"));
    println!("{:?}", s.trim().find("Ursinus"));
    println!("{}", "apple" < "banana");
    println!("{}", "apple" == "Apple");
}
```

```
[Hello, Ursinus!]
  HELLO, URSINUS!  
true
  Welcome, Ursinus!  
Some(7)
true
false
```

- `trim()` removes spaces from both ends, which you used when reading input.
- `to_uppercase()` and `to_lowercase()` change the case. They return a *new* string, and leave the original alone.
- `find` returns the position, as `Some(7)`, or `None` if the text is not found.
- `==` compares the *contents* of two strings. Strings are ordered like a dictionary, so `<` works too.

How would you make a test for "yes" ignore whether the user typed `YES`, `Yes`, or `yes`?

[( )] Check each spelling separately
[(X)] Compare `answer.to_lowercase() == "yes"`

# Part 3: Building Strings

## Discuss

You want to print `Alice is 19 years old` from a name and an age. Is there a way to do it without a separate `println!` for each piece?

## Do

```rust
fn main() {
    let name = "Alice";
    let age = 19;

    let sentence = format!("{} is {} years old", name, age);
    println!("{}", sentence);

    let greeting = String::from("Hello, ") + name + "!";
    println!("{}", greeting);
}
```

```
Alice is 19 years old
Hello, Alice!
```

`format!` works just like `println!` but returns the text instead of printing it. It is the clearest way to build a string from pieces. The `+` operator also joins strings, but the left side must be a `String`.

# Part 4: Escape Characters

## Discuss

How could you print a message that contains double quotes, such as `She said "hello"`? The double quote already means "the string ends here". There must be a way to say "a quote that is part of the text".

## Do

A backslash `\` starts an *escape*: it means that the next character has a special meaning.

| Escape | Meaning |
|-|-|
| `\n` | a new line |
| `\t` | a tab |
| `\"` | a double quote |
| `\\` | one backslash |

```rust
fn main() {
    println!("She said \"hello\"");
    println!("Name:\tAda\nField:\tComputing");
    println!("C:\\Users\\ada");
    println!(r"A raw string keeps \n as it is");
}
```

```
She said "hello"
Name:	Ada
Field:	Computing
C:\Users\ada
A raw string keeps \n as it is
```

A *raw string*, written `r"..."`, has no escapes, which is handy for file paths and patterns. If you need a quote inside a raw string, use `r#"..."#`.

What does `println!("a\tb")` print between `a` and `b`?

[( )] The letters `\t`
[(X)] A tab, which looks like a gap

# Part 5: One Character at a Time

## Discuss

How many vowels are in "Ursinus"? Count them as you would by hand, and say what steps you take: look at a letter, decide, and keep a tally. A program does the same, with a *loop*.

## Do

`chars()` gives you each character in turn. `for` repeats the block once for each of them (the iteration walk-through covers `for` in more depth):

```rust
fn main() {
    let word = "Ursinus";
    let mut vowels = 0;
    for c in word.chars() {
        if "aeiouAEIOU".contains(c) {
            vowels += 1;
        }
    }
    println!("{} has {} vowels", word, vowels);

    let shout: String = word.chars().map(|c| c.to_ascii_uppercase()).collect();
    println!("{}", shout);
}
```

```
Ursinus has 3 vowels
URSINUS
```

The variable `vowels` is a *tally*: it starts at 0 and changes as the loop goes. The second part builds a new string, one character at a time, from the old one (`map` changes each character, and `collect` gathers them). You do not need to memorize that line; look at it and say what it does.

Write a function `count_letter(text: &str, letter: char) -> u32` of your own, with a doc comment and two tests, and commit it.
