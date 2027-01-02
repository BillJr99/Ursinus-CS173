---
layout: assignment
permalink: /Assignments/MiniCrypto
title: "CS173: Intro to Computer Science - Public-Key Cryptography"

info:
  coursenum: CS173
  points: 100
  purpose: "To implement a miniature version of RSA public-key encryption, by looping over the characters of a message."
  goals:
    - To implement mathematical theory in the Rust programming language
    - To apply provided library functions and build on them
    - To implement algorithms that iterate over the characters of a string
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Working start"
        one: "Little or no code runs yet."
        two: "Part of the program runs, for example primes are found, but no keys are made."
        three: "Primes are chosen and a key pair is generated and printed on a simple case, and you can show it."
      - description: "Questions for feedback"
        one: "No questions or notes."
        two: "A question or a blocker is described, but not what you tried."
        three: "Specific questions about what is hard, with what you already tried."
      - description: "Submitted on time"
        one: "Submitted two or more days late, or not at all."
        two: "Submitted up to one day late."
        three: "Submitted on or before the due date and time."
      - description: "Documentation"
        one: "No comments and no README or notes."
        two: "Some comments or a short README, but not both, or they do not say how to run it."
        three: "Functions have Javadoc comments and a short README says what works so far and how to run it."
      - description: "Files and organization"
        one: "Most of what the directions ask for is missing (the source code and a short README)."
        two: "Most files are present but the layout is messy, or there is build output or an old copy mixed in."
        three: "The files the directions ask for are present (the source code and a short README), neatly laid out, with nothing extra."
      - description: "Naming"
        one: "Your names ignore what the assignment specifies or are mostly single letters."
        two: "Some of your required names are right, but your other names are unclear or inconsistent."
        three: "Required names are right, and your other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 8
      description: is_prime
      preemerging: The function does not exist
      beginning: The function exists but is wrong for some small numbers (0, 1, or 2)
      progressing: The function is right, except for a performance problem or an edge case
      proficient: is_prime checks 2 up to n - 1 with a loop, and is correct for 0, 1, 2, 91, and 101
    - weight: 8
      description: Key Generation
      preemerging: No keys are generated
      beginning: Keys are generated but fail to decrypt
      progressing: Keys work, but C is not larger than 255
      proficient: Two primes of 2 to 3 digits are chosen, C = A * B is above 255, M = (A - 1)(B - 1), E is coprime to M, and D is its modular inverse
    - weight: 8
      description: Key Printing
      preemerging: Keys are not shown
      beginning: Only one key is shown
      progressing: Both are shown, but the roles of E, D, and C are unclear
      proficient: The public key (E, C) and the private key (D, C) are printed with labels, and the README says which can be shared
    - weight: 5
      description: Encrypting a Message
      preemerging: No encryption
      beginning: Single numbers are encrypted
      progressing: A string is encrypted, but a loop bug drops characters
      proficient: A loop encrypts every character of a string with a partner's (E, C) and returns or prints one number per character
    - weight: 5
      description: Use of First Draft Feedback
      preemerging: The final draft leaves the issues raised in the feedback unchanged
      beginning: You started a revision, but the main issue remains
      progressing: You addressed the main issue, but some feedback still applies
      proficient: Your revisions address the feedback on your first draft
    - weight: 10
      description: Decrypting a Message
      preemerging: No decryption
      beginning: A single number is decrypted
      progressing: A list is decrypted, with the wrong ending
      proficient: A loop decrypts every number with (D, C) back into the original text, with a clear way to know when to stop
    - weight: 8
      description: Round-Trip Test
      preemerging: No test
      beginning: A test exists but is not run
      progressing: The test passes for one message
      proficient: A test encrypts and decrypts several messages (including one with spaces and punctuation) and gets the originals back
    - weight: 8
      description: Partner Exchange
      preemerging: No exchange was attempted
      beginning: Keys were shared, but no partner message was read
      progressing: A partner's message was decrypted, with a note missing
      proficient: The README records your partner (by initials or a pseudonym), the public key you used, and the message you both decrypted
    - weight: 10
      description: Explanation in the README
      preemerging: No explanation
      beginning: The README restates the steps
      progressing: The README explains public and private keys, with one error
      proficient: The README explains in your own words why anyone can encrypt but only you can decrypt, and why the encryption and decryption functions are the same function
    - weight: 5
      description: Submitted on time
      preemerging: Not submitted before it closes, 10 days after the due date.
      beginning: Submitted two or more days late, before it closes. The 10% per day late penalty also applies.
      progressing: Submitted up to one day late. The 10% late penalty also applies.
      proficient: Submitted on or before the due date and time.
    - weight: 5
      description: "Submission Logistics: All Files Included"
      preemerging: "Several required files are missing, so your work cannot be run or graded"
      beginning: "One or two required files are missing, and you had to be asked for them"
      progressing: "You included every required file but one minor item (such as the README or a test file)"
      proficient: "Every file the instructions list is in your repository, and you submitted the repository address as directed"
    - weight: 5
      description: "Submission Logistics: Nothing Extraneous"
      preemerging: "Your repository holds build output, editor files, secrets, or copied code that is not yours"
      beginning: "You committed build output or stray files (such as target/, __pycache__/, or .DS_Store)"
      progressing: "You included one unneeded file"
      proficient: "You committed only the requested files, and .gitignore keeps build output and editor files out"
    - weight: 5
      description: Documentation
      preemerging: "You included no README and no comments"
      beginning: "Your README or comments exist but do not describe your work"
      progressing: "Your README describes your work and answers most questions, and your comments mostly restate the code"
      proficient: "Your README describes what you did and how to run it and answers every question, your comments explain the non-obvious steps, and every function has a doc comment"
    - weight: 5
      description: Organization and Naming
      preemerging: "Files and folders are named so that their purpose cannot be told"
      beginning: "Names are inconsistent, or files are in the wrong folders"
      progressing: "Most of your names are descriptive, and a few depart from your own convention or from names the instructions give"
      proficient: "Your files, folders, functions and variables use the names the instructions give, and your other names are descriptive and follow one reasonable convention of your choosing (Rust conventions are a good choice but are not required), and your repository is easy to navigate"
    - weight: 5
      description: Code Style
      preemerging: "Your code is not formatted and departs significantly from the style guide"
      beginning: "Your code is only partly formatted"
      progressing: "Your code is formatted with cargo fmt, except in one or two places"
      proficient: "Your code is formatted with cargo fmt, has no compiler or linter warnings, and follows the course style guide"
  readings:
    - rtitle: "Iteration Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-iteration.md"
    - rtitle: "Strings Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-strings.md"
  questions:
    - "What do you notice about the encryption and decryption functions?"
    - "Why can anyone encrypt a message to you, but only you can decrypt it?"

tags:
  - crypto
  - iteration

---

## Purpose

When you shop online, your card number travels over a network that anyone can read. *Public-key cryptography* lets you lock a message with a key that you give to everyone, so that only you can unlock it with a key that you keep secret. In this assignment, you will build a miniature version of the RSA algorithm, by looping over the characters of a message \[[^1], [^2], [^3], [^4]\]. The numbers are small, so this is a demonstration and not secure encryption.

Read the [Iteration walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-iteration.md) and the [Strings walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-strings.md) first. This assignment gives less help as it goes: Step 1 is mostly given, Step 2 gives signatures, and Step 3 gives goals.

[^1]: William M. Mongan. 2012. An integrated introduction to network protocols and cryptography to high school students (abstract only). In Proceedings of the 43rd ACM technical symposium on Computer Science Education (SIGCSE '12). ACM, 664. DOI:[https://doi.org/10.1145/2157136.2157364](https://doi.org/10.1145/2157136.2157364)
[^2]: William M. Mongan. 2011. Networking Applications, Protocols, and Cryptography with Java. Google CS4HS Workshop at the University of Pennsylvania, Philadelphia, PA.
[^3]: William M. Mongan. 2012. Networking Applications, Protocols, and Cryptography with Java. Tapia Workshop at the University of Pennsylvania, Philadelphia, PA.
[^4]: Bell, Witten, and Fellows. 1998. Computer Science Unplugged - Public Key Encryption. Available at [Kid Krypto (PDF)](https://raw.githubusercontent.com/uccser/cs-unplugged-classic/90578e4130f6ee9e53e20d551dec7512ad48296b/static/documents/activities/public-key-encryption/unplugged-18-public_key_encryption_0.pdf)

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from a project folder use `run cargo run`.

In your `cs173-labs` repository, make `run cargo new minicrypto` inside a folder `crypto`. Download [`rsamath.rs`]({{ site.baseurl }}/files/asmt-minicrypto-rust/rsamath.rs) into `src`, and start `main.rs` with `mod rsamath; use rsamath::{coprime, endecrypt, mod_inverse};`. Do not edit `rsamath.rs`. It provides the arithmetic:

| Function | What it does |
|-|-|
| `coprime(m)` | Returns a number greater than 2 that shares no factor with `m`. |
| `mod_inverse(e, m)` | Returns `d` so that `e * d` leaves remainder 1 when divided by `m`. |
| `endecrypt(x, key, c)` | Encrypts or decrypts `x` with `key` and `c`. |
| `gcd(a, b)` | Returns the greatest common divisor. |

### Step 1: Generate a Key Pair

A number `N` is prime if no number from 2 to `N - 1` divides evenly into it. Write `is_prime`:

```rust
/// Return true if `n` is prime: no number from 2 up to n - 1 divides it evenly.
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for k in 2..n {
        if ______ {
            return false;
        }
    }
    true
}
```

Then make a key pair from two primes `A` and `B`, each 2 to 3 digits long:

1. Compute `C = A * B`. The ASCII table has 128 entries, so `C` must be larger than 127 (use larger than 255 if you want the extended table).
2. Compute `M = (A - 1) * (B - 1)`.
3. Compute `E = coprime(M)`.
4. Compute `D = mod_inverse(E, M)`.

Your public key is `(E, C)` and can be shared. Your private key is `(D, C)`: keep `D` secret. Write a function that takes `a` and `b` and returns `(e, d, c)`, and print both keys. For example, with `A = 101` and `B = 103`, you get a public key of `(7, 10403)` and a private key of `(8743, 10403)`.

### Step 2: Encrypt and Decrypt (signatures given)

```rust
fn encrypt_message(message: &str, e: u64, c: u64) -> Vec<u64> { /* ... */ }
fn decrypt_message(values: &[u64], d: u64, c: u64) -> String { /* ... */ }
```

For `encrypt_message`, loop over `message.chars()`, turn each character into its number with `ch as u64`, encrypt it with `endecrypt(x, e, c)`, and push the result onto a `Vec` (`out.push(...)`). For `decrypt_message`, loop over the numbers, decrypt each with `endecrypt(v, d, c)`, and turn the result back into a character with `as u8 as char`, adding it to a `String` with `push`. **What do you notice about the encryption and decryption functions?** (They use the same `endecrypt`: only the key changes.)

### Step 3: Talk to a Partner (goal only)

Your goal: send a secret message to a partner, and read theirs. Trade public keys (by email, Teams, or on the board), encrypt a message with **their** public key, and send them the list of numbers. Decrypt the list they send you with **your** private key. Add a `main` that lets you type a message and prints the numbers, and lets you paste numbers separated by spaces and prints the text. Write a test that encrypts and decrypts at least three messages and gets the originals back, including one with spaces and punctuation.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `crypto/minicrypto` (with `rsamath.rs` unchanged, your `main.rs`, and your tests) and `crypto/README.md` with your keys (the public key only!), your partner exchange, and your answers to the bolded question and the questions below. **Never put your private key or `D` in your README or in a commit message.** No `target/` folder.

**First draft:** a plan and a working start (see the scoring guide above) are due on the first draft date.

## How It Is Graded

The rubric counts each step of the algorithm, your test, your partner exchange, and your explanation, and the submission practices that apply to every assignment: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `run cargo test` passes, and `run cargo run` round-trips a message.
- [ ] `C` is larger than 255, and `A` and `B` are prime (checked by `is_prime`).
- [ ] Only the public key appears in the README and the commits.
- [ ] You decrypted a partner's message.
- [ ] `git status` is clean, and no `target/` is committed.
