---
layout: assignment
permalink: /Assignments/MIDI
title: "CS173: Intro to Computer Science - Audio Synthesis with Functions"

info:
  coursenum: CS173
  points: 100
  purpose: "To build a melody from small functions with parameters and return values, and to write it to a sound file you can play."
  goals:
    - To implement functions to facilitate code re-use
    - To invoke functions that may accept parameters
    - To test functions that return decimal values
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Working start"
        one: "Little or no code runs yet."
        two: "Part of the program runs, or it runs only on the simplest case."
        three: "The core of the program runs on a simple case, and you can show it."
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
        three: "Functions have doc comments and a short README says what works so far and how to run it."
      - description: "Files and organization"
        one: "Most of what the directions ask for is missing (the source code and a short README)."
        two: "Most files are present but the layout is messy, or there is build output or an old copy mixed in."
        three: "The files the directions ask for are present (the source code and a short README), neatly laid out, with nothing extra."
      - description: "Naming"
        one: "Your names ignore what the assignment specifies or are mostly single letters."
        two: "Some of your required names are right, but your other names are unclear or inconsistent."
        three: "Your required names (the functions and files the directions name) are right, and your other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 5
      description: midi_to_frequency
      preemerging: The function does not exist
      beginning: The function exists but returns wrong values
      progressing: The function is right for A4 (440 Hz) but wrong for other notes
      proficient: midi_to_frequency(69) is 440 and midi_to_frequency(60) is about 261.63, and it has a test
    - weight: 5
      description: Use of First Draft Feedback
      preemerging: The final draft leaves the issues raised in the feedback unchanged
      beginning: You started a revision, but the main issue remains
      progressing: You addressed the main issue, but some feedback still applies
      proficient: Your revisions address the feedback on your first draft
    - weight: 10
      description: beats_to_seconds
      preemerging: The function does not exist
      beginning: The function exists but ignores the tempo
      progressing: The function works for one tempo
      proficient: beats_to_seconds(beats, beats_per_minute) returns the length of a note in seconds, with a test at 60 and 120 beats per minute
    - weight: 10
      description: play_note and rest
      preemerging: Neither function exists
      beginning: One of them exists, but does not add to the song
      progressing: Both exist, with a wrong length for one
      proficient: play_note and rest append the right number of samples to the song, given a note, beats, and tempo, and the song length matches the expected number of samples
    - weight: 10
      description: "Melody: Length and Variety"
      preemerging: The melody has fewer than 8 notes
      beginning: The melody has 8 to 15 notes, or only one note value
      progressing: The melody has 16 notes with some variety
      proficient: The melody has at least 16 notes, with at least 4 different pitches, 2 different lengths, and a rest
    - weight: 10
      description: "Melody: Built From Functions"
      preemerging: Everything is in main
      beginning: Functions are written but not called more than once
      progressing: Functions are called repeatedly, with one repeated block of code
      proficient: A phrase function plays a repeated section, and the song is built by calling functions and not by repeated pasted code
    - weight: 10
      description: The WAV File Plays
      preemerging: melody.wav is missing
      beginning: melody.wav exists but is silent or will not open
      progressing: melody.wav plays, but the length is wrong
      proficient: melody.wav is committed, opens in a player, and is the length the README says it is
    - weight: 10
      description: Tests
      preemerging: No tests exist
      beginning: Tests exist but fail
      progressing: Tests pass for some functions
      proficient: Every function except write_wav and tone has a passing test, with decimals compared by a tolerance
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
    - rtitle: "Functions Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-functions.md"
  questions:
    - "What is your melody, and what functions did you write?"
    - "How long is your sound file, and how did you work it out?"

tags:
  - functions
  - audio

---

## Purpose

Music is a good place to see why functions matter. A song repeats phrases, and the same note-playing step happens over and over with different pitches and lengths. In this assignment, you will write a few small functions and build a melody out of them. The result is a sound file that you can play.

Read the [Functions walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-rust-functions.md) first. You need no libraries: sound is just a long list of numbers (about 44,100 per second), and we give you the code that writes them to a `.wav` file \[[^1]\].

## What to Do

Run every `cargo` command in the course container from [Lab 2](Containers): from a project folder use `run cargo run`.

Make a Cargo project `audio` in your `cs173-labs` repository (`run cargo new audio`). Download [`wav.rs`]({{ site.baseurl }}/files/asmt-audio/wav.rs) and [`main.rs`]({{ site.baseurl }}/files/asmt-audio/main.rs), put them in `audio/src` (replace the `main.rs` that Cargo made), and run `run cargo run`. It writes `melody.wav`, a half-second A note. Play it with any audio player. (Do not edit `wav.rs`.)

This assignment gives less help as it goes: Part 1 is given in full, Part 2 has the signatures, and Parts 3 and 4 are goals.

### Part 1: From Note Numbers to Frequencies (given in full)

MIDI numbers each key on a piano: 60 is middle C, 69 is the A above it. The frequency in hertz of note `n` is `440 * 2^((n - 69) / 12)`. Add this function, and call it from `main` to play middle C:

```rust
/// Return the frequency in hertz of a MIDI note number (69 is A, at 440 Hz).
fn midi_to_frequency(note: u32) -> f64 {
    440.0 * 2.0_f64.powf((note as f64 - 69.0) / 12.0)
}
```

`midi_to_frequency(69)` is `440` and `midi_to_frequency(60)` is about `261.63`. Add a test for each (compare with a tolerance).

### Part 2: Tempo, Notes, and Rests (signatures given)

Write these functions, each with a `///` comment and a test:

```rust
fn beats_to_seconds(beats: f64, beats_per_minute: f64) -> f64 { /* ... */ }
fn play_note(song: &mut Vec<i16>, note: u32, beats: f64, beats_per_minute: f64) { /* ... */ }
fn rest(song: &mut Vec<i16>, beats: f64, beats_per_minute: f64) { /* ... */ }
```

- `beats_to_seconds` returns how long a note lasts: at 60 beats per minute, one beat is one second.
- `play_note` appends the note's samples to the song: `song.extend(tone(...))`.
- `rest` appends silence: the same number of samples as a note of that length, but each one is `0`.

(`&mut Vec<i16>` means that the function receives the song and may add to it. You will learn why it is written that way later; for now, copy the pattern.)

### Part 3: A Phrase (goal only)

Your goal: a function `play_phrase` that plays a short run of notes, and that is called at least twice in your song, once at the start and once again later, so that the song repeats. Choose its parameters yourself, so that you can play the same phrase at a different pitch (hint: a note number to start on).

### Part 4: Your Melody (goal only)

Compose a melody of **at least 16 notes**, using at least 4 different pitches, 2 different lengths, and a rest. Build it by calling your functions (not by repeating pasted code). Run it to write `melody.wav`, listen to it, and commit it. Be creative: a familiar tune, or one of your own.

## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain the `audio` project (with `wav.rs` unchanged, your `main.rs`, and `Cargo.toml`), the `melody.wav` your program makes, and an `audio/README.md` that describes your melody (and what it is), explains each function you wrote, and says how long the sound file is and why. No `target/` folder.

**First draft:** a plan and a working start (see the scoring guide above) are due on the first draft date. Use the feedback in your final draft.

## How It Is Graded

The rubric counts each function, your melody, whether the file plays, your tests, and the submission practices that apply to every assignment: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `run cargo test` passes and `run cargo run` writes `melody.wav`.
- [ ] You can play `melody.wav`.
- [ ] Your melody has at least 16 notes, 4 pitches, 2 lengths, and a rest, and a phrase repeats.
- [ ] No sample code is pasted more than once; repeated code is a function.
- [ ] `git status` is clean, and `target/` is not committed.

[^1]: Note numbers and frequencies: [https://www.inspiredacoustics.com/en/MIDI_note_numbers_and_center_frequencies](https://www.inspiredacoustics.com/en/MIDI_note_numbers_and_center_frequencies). The WAV file layout: [https://www.mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html](https://www.mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html).
