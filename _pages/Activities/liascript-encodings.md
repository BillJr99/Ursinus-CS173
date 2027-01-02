<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-encodings.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->
# Number Systems and Encodings: Text and Color

Everything a computer stores is a number, and every number is bits. A letter is a number. A color is three numbers. This walk-through shows how to write numbers in binary and hexadecimal, and how text and color become numbers.

A fully worked example, with one number and one word checked by hand and then in Python, is in the [Worked Encodings Tutorial](https://www.billmongan.com/Ursinus-CS173/Tutorials/EncodingsWorked).

**What you will be able to do**

- Write a number in decimal, binary, and hexadecimal, and convert between them.
- Find the code for a character, and explain how upper and lower case differ.
- Describe a color as red, green, and blue values, and write it in hexadecimal.
- Count how many colors a given number of bits can represent.

> Every program on this page was compiled and run in the course container ([Lab 2](https://www.billmongan.com/Ursinus-CS173/Labs/Containers)) before it was published. Type each one yourself.

# Part 1: Number Systems

## Discuss

We write numbers in *base 10*: each place is worth ten times the one to its right. Binary is *base 2*: each place is worth twice the one to its right, and the only digits are 0 and 1. Hexadecimal is *base 16*, with sixteen digits: 0 to 9, then `a` to `f` for 10 to 15. Before you run anything, what is the value of 255 in binary, and in hexadecimal? How about 256?

## Do

```rust
fn main() {
    println!("{} {:b} {:x}", 255, 255, 255);
    println!("{} {:b} {:x}", 256, 256, 256);
}
```

```
255 11111111 ff
256 100000000 100
```

In `println!`, `{:b}` prints a number in binary and `{:x}` prints it in hexadecimal. A hexadecimal digit stands for exactly four bits, so two hexadecimal digits are exactly one byte: `ff` is `1111 1111`. That is why programmers like hexadecimal; it is short, and it lines up with the bits.

What is the binary number `1010` in decimal?

[( )] 12
[(X)] 10
[( )] 8

# Part 2: Text Is Numbers

## Discuss

How could a computer store the letter `A`? It cannot store a letter, only a number, so we need an agreement about which number means which letter. The oldest widely used agreement is *ASCII*. What do you think the number for `A` is? Would `B` be the next number?

## Do

```rust
fn main() {
    let c = 'A';
    println!("{} {}", c, c as u8);
    println!("{}", 66u8 as char);
    println!("{}", 'b' as u8 - 'B' as u8);
    println!("{:08b} {:08b}", b'B', b'b');
}
```

```
A 65
B
32
01000010 01100010
```

- `c as u8` turns a character into its number, and `66u8 as char` turns the number back into a character.
- `b'B'` is a shortcut for the number of `B`.
- Upper and lower case letters are exactly 32 apart, and in binary they differ in a single bit (the one worth 32).
- The newline character `\n` is number 10, and a space is 32.

Read the two binary numbers above and find the bit that differs. Then write out the ASCII numbers for your own name:

```rust
fn main() {
    for b in "Ursinus".bytes() {
        print!("{} ", b);
    }
    println!();
}
```

```
85 114 115 105 110 117 115 
```

How would a function that asks "is this character lower case?" work, using only these numbers? Here is one, to read:

```rust
fn is_lower(c: char) -> bool {
    c >= 'a' && c <= 'z'
}

fn main() {
    println!("{} {} {}", is_lower('q'), is_lower('Q'), is_lower('5'));
}
```

```
true false false
```

A `char` fits in a fixed number of bits, but a piece of text is as long as you like. How can a program know where a piece of text ends? Discuss two ways, such as storing the length first, or placing a special value at the end. (Rust's `&str` stores a length with a pointer to the text.)

# Part 3: Color Is Three Numbers

## Discuss

A screen makes every color by mixing red, green, and blue light. Each of the three gets a number from 0 to 255 (one byte). What is the biggest value any one color can have? How many different colors does that allow in all? What do all the greys have in common?

## Do

Visit [the RGB color table](https://www.rapidtables.com/web/color/RGB_Color.html), choose a color you like, and note its red, green, and blue values. Then:

```rust
fn main() {
    let (r, g, b) = (255u8, 128u8, 0u8);
    println!("#{:02x}{:02x}{:02x}", r, g, b);

    println!("{} colors", 256u32.pow(3));
    println!("{} greys", 256);

    println!("complement: {} {} {}", 255 - r, 255 - g, 255 - b);
    println!("{:?}", u8::from_str_radix("80", 16));
}
```

```
#ff8000
16777216 colors
256 greys
complement: 0 127 255
Ok(128)
```

- `{:02x}` prints a number in hexadecimal, at least two digits wide, padded with a zero. The web writes colors as `#rrggbb`.
- Three bytes give $256 \times 256 \times 256$ = 16,777,216 colors.
- A grey has equal red, green, and blue, so there are 256 of them, including black (`#000000`) and white (`#ffffff`).
- The complement of a color is the color that makes white light when added to it. Each part is `255` minus the original.
- `u8::from_str_radix("80", 16)` reads hexadecimal text back into a number.

What are the red, green, and blue values of `#3366cc`? Work it out by hand, then check with `from_str_radix`.

## Check Yourself

What is the largest value of one color part?

[( )] 100
[( )] 256
[(X)] 255
