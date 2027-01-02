---
layout: default-standard
permalink: /Tutorials/EncodingsWorked
title: "CS173: Intro to Computer Science - Worked Encodings Example"
tags:
  - encodings
  - tutorial
---

<h1 style="position:absolute;width:1px;height:1px;margin:-1px;padding:0;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap;border:0">{{ page.title }}</h1>

This page works one number and one short word through every encoding in the
[Number Systems and Encodings](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-encodings.md)
deck, by hand first and then checked with Python. The values are `93` and `Café`,
which do not appear in the graded assignments.

## The Number 93

### Decimal to binary

Binary places are powers of two: 1, 2, 4, 8, 16, 32, 64, 128. Take the largest that
fits into 93, subtract, and continue:

```
93 - 64 = 29
29 - 16 = 13
13 -  8 =  5
 5 -  4 =  1
 1 -  1 =  0
```

The places used are 64, 16, 8, 4 and 1, so the bits from 64 down to 1 are
`1011101`. Pad the front with a zero to fill a byte:

```
0101 1101
```

### Binary to hexadecimal

Group the bits into fours from the right and read each group as one hex digit:
`0101` is 5 and `1101` is 13, which is `d`. So:

```
0101 1101 = 0x5d
```

### Negative 93 in two's complement

To write `-93` in an 8-bit two's-complement byte, start from `+93`, invert every
bit, then add 1:

```
 0101 1101   (+93)
 1010 0010   (invert)
 1010 0011   (add 1)
```

`1010` is `a` and `0011` is `3`, so `-93` is `0xa3`. Check it: the leftmost bit is
1, so the byte is negative, and its unsigned value `0xa3` is 163. Subtract 256:
`163 - 256 = -93`.

## The Text `Café`

### ASCII characters

ASCII gives each character a number from 0 to 127. Look up the three plain
letters, then write their bytes in the same three forms:

| Character | Decimal | Hex | Binary |
|---|---:|---:|---|
| `C` | 67 | `0x43` | `0100 0011` |
| `a` | 97 | `0x61` | `0110 0001` |
| `f` | 102 | `0x66` | `0110 0110` |

Every byte begins with `0`, because ASCII only uses the low seven bits. That is
why there is room for an eighth bit that means something else.

### UTF-8 for `é`

`é` is outside ASCII. Its Unicode code point is `U+00E9`, which is 233 in decimal,
or `1110 1001` in binary. UTF-8 stores a code point from 128 to 2047 in two
bytes: the first starts `110`, the second starts `10`, and the remaining bits
carry the code point.

Split 233 into a high part of 5 bits and a low part of 6 bits:

```
233      = 0b00011101001
high 5   = 00011          -> 110 00011 = 0xc3
low 6    = 101001         -> 10 101001 = 0xa9
```

So the whole string `Café` is the five bytes `43 61 66 c3 a9`. UTF-8 is
backwards-compatible: characters below 128 keep exactly their ASCII byte, and
only the larger ones grow.

## Python Confirms It

Run this in Python. It computes everything above without being told the answers:

```python
n = 93
print(bin(n), hex(n))
neg = (-n) & 0xFF
print(bin(neg), hex(neg))

s = "Café"
print([ord(c) for c in s])
print(list(s.encode("utf-8")))
print([hex(b) for b in s.encode("utf-8")])
print(s.encode("ascii", "replace"))
```

Output:

```text
0b1011101 0x5d
0b10100011 0xa3
[67, 97, 102, 233]
[67, 97, 102, 195, 169]
['0x43', '0x61', '0x66', '0xc3', '0xa9']
b'Caf?'
```

`(-n) & 0xFF` keeps the low eight bits, which is exactly the two's-complement
byte. `ord` reads the code points, `encode("utf-8")` produces the bytes, and the
last line shows why ASCII alone cannot hold `é`: the replacement character `?`
takes its place.
