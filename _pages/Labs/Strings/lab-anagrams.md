---
layout: assignment
permalink: /Labs/Anagrams
title: "CS173: Intro to Computer Science - Anagram Solver"


info:
  coursenum: CS173
  points: 100
  goals:
    - "To manipulate <code>String</code> variables"
  rubric:
    - weight: 12
      description: "Part 1: a function takes two Strings and returns true if they are anagrams, and false otherwise"
      preemerging: "No anagram function exists, or it does not compile or run"
      beginning: "It returns a result, but only for words of the same length in the same order"
      progressing: "It is right for bat and tab, but wrong for words that differ in length or only in one letter"
      proficient: "It returns true for bat and tab, false for bat and bad, and false for words of different lengths"
    - weight: 7
      description: "Part 1: counts repeated letters correctly (for example, noon and none)"
      preemerging: "Repeated letters are not considered"
      beginning: "It checks only that each letter appears at least once"
      progressing: "It counts letters correctly for most repeats, but is wrong on a word with three or more of the same letter"
      proficient: "It compares letter counts (or sorted letters), so repeated letters match exactly"
    - weight: 11
      description: "Part 2: a function accepts the available characters, a character, and a position"
      preemerging: "No puzzle function exists"
      beginning: "A function exists, but it does not take all three inputs"
      progressing: "It takes all three inputs, but the position is off by one or ignores the character"
      proficient: "It takes the String, the character and the position, and checks both the anagram and that the character is at that position"
    - weight: 9
      description: "Reads the dictionary file words_alpha.txt one line at a time"
      preemerging: "The dictionary is not read"
      beginning: "The file is opened, but the program crashes or reads only part of it"
      progressing: "Every line is read, but the file path only works on your machine or the file is not closed"
      proficient: "Every line is read with a Scanner or reader, the file is in the project folder with a relative path, and it is closed"
    - weight: 11
      description: "Prints each dictionary word that is an anagram of your String with the given character at the given position, and only those"
      preemerging: "Nothing is printed"
      beginning: "Words print, but they are not filtered, so non-matches appear"
      progressing: "Matching words print, with some matches missed or one non-match printed"
      proficient: "Every matching word prints, and no other word does"
    - weight: 4
      description: "Reuses the Part 1 anagram function for Part 2"
      preemerging: "Part 2 does not use the anagram function"
      beginning: "The anagram code is copied into Part 2"
      progressing: "Part 1 is called, but the anagram check is also repeated"
      proficient: "Part 2 calls the Part 1 function and adds only the character and position check"
    - weight: 15
      description: "Part 3: unit tests for every non-main function, and they pass"
      preemerging: "No unit tests are present, or they are only printed output in main"
      beginning: "Trivial tests exist in a unit test framework for some functions"
      progressing: "Tests exist for every function, but they miss boundary cases such as empty strings, different lengths and repeated letters"
      proficient: "Every non-main function has several tests that cover true and false cases and boundaries, and all of them pass"
    - weight: 6
      description: "Answers the README question: sketches which functions you need and the order main calls them"
      preemerging: "No sketch is in the README"
      beginning: "A list of functions is given with no call order"
      progressing: "The functions and their order are given, but they do not match the program you wrote"
      proficient: "The functions and the order main calls them are described before you began, and they match the program"
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days after the due date, not submitted before the 10 day lock, or turned in during finals week"
      beginning: "Submitted 2 to 5 days after the due date, so the 10% per day late penalty applies"
      progressing: "Submitted within one day after the due date, so one 10% late penalty applies"
      proficient: "Submitted on or before the due date and time"
    - weight: 3
      description: "Submission logistics"
      preemerging: "Nothing reached the place the directions name, or the file cannot be opened"
      beginning: "Submitted in the wrong place or form (for example a loose .java file instead of the exported project ZIP, or several separate uploads), or the link or file opens only after you are asked to fix it"
      progressing: "Submitted in the right place and form, with one small slip: the ZIP has an extra wrapper folder, or a second upload was needed"
      proficient: "Submitted once, in the right place and form: one exported project ZIP on the course submission page"
    - weight: 5
      description: "Documentation"
      preemerging: "No README is included and the functions have no comments"
      beginning: "A README is present but does not describe the program or how to run it, or comments exist for only a few functions; the README says how to run it and where the dictionary file must be"
      progressing: "A README describes what you did and how to use the program, and most functions have javadoc style comments, with one gap"
      proficient: "A README describes what you did, how you did it, and how to use the program, and every function has a javadoc style comment that says what it does, its parameters, and what it returns; the README says how to run it and where the dictionary file must be"
    - weight: 3
      description: "All required files included"
      preemerging: "Most of the items under What to Turn In are missing, or the submission does not open"
      beginning: "About half of the required items are present: the Java file, the unit test file, the README, and the exported project"
      progressing: "Every required item is present except one, or one required item is empty or will not open"
      proficient: "Every required item is present and opens: the Java file, the unit test file, the README, and the exported project"
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "The submission is mostly clutter: compiled .class files, build or dist output, OS or editor files, or other projects, or several old copies of the work"
      beginning: "Several unrelated items are included: compiled .class files, build or dist output, OS or editor files, or other projects"
      progressing: "One stray item is included (for example one duplicate, one OS or editor file, or one build folder)"
      proficient: "Only the required items are submitted: no compiled .class files, build or dist output, OS or editor files, or other projects, no duplicate or old copies, and no passwords or keys"
    - weight: 4
      description: "Organization"
      preemerging: "Code is hard to read: indentation and spacing are mostly missing or inconsistent, and the project has no clear layout"
      beginning: "Indentation and spacing are mostly appropriate with several inconsistencies, and one method does most of the work"
      progressing: "Indentation and spacing are consistent with one or two exceptions, and the code follows the Style Guide to a great extent with a few areas to improve"
      proficient: "Indentation and spacing are consistent everywhere, the code is split into short methods in a logical order, and it substantially follows the course Style Guide"
    - weight: 3
      description: "Naming"
      preemerging: "Names mostly ignore what the assignment specifies, and other names are single letters or give no clue to their purpose"
      beginning: "Some required names are wrong or missing (the anagram and puzzle functions and their test methods), or the other names follow no consistent convention"
      progressing: "Required names are exact, and other names are clear and mostly consistent, with a few unclear or inconsistent ones"
      proficient: "Every required name is exact (the anagram and puzzle functions and their test methods), and all other names are meaningful and follow one reasonable convention of your choosing, applied consistently, including the names of the files you submit"
  readings:
    - rtitle: "File I/O Activity and Examples"
      rlink: "../Activities/FileIO"    
  questions:
    - "What functions do you need to write to solve this problem?  Before you begin, sketch them out first on paper or in a text file, and describe which functions you would call from <code>main</code> and in what order."
    
tags:
  - strings
  
---

In this lab, you will manipulate `String`s by computing all the anagrams of a given word in a dictionary.  

## Part 1: Anagram Finder

Two words are anagrams if they contain the same letters.  For example, `bat` and `tab` are anagrams, because they each contain one letter `a`, one letter `b`, and one letter `t`.

Write a function that takes as parameters a two `String` variables to check if they are anagrams of each other.  Return `true` if they are anagrams, and `false` otherwise.  

You can choose your approach for determining if two words are anagrams.  For example, you can loop over each character in each word, count the number of each character, and ensure they are equal across both `String`s.  If you are looking for a challenge, you can also sort the letters in each word, and the resulting `String`s should be equal (for example, both `bat` and `tab` sort to the same `String` `abt`).

## Part 2: Puzzle Solver

Next, write a new function that operates similarly to the anagram finder, but allows you to also specify a character and a position.  This function should accept a `String` representing your available characters, a character, and a position. 

We provide a [dictionary file](https://raw.githubusercontent.com/dwyl/english-words/master/words_alpha.txt) that you can download into your project and read into a series of `String` variables, one line at a time.  [Read the dictionary file](../Activities/FileIO), one line at a time, and pass each line along with the `String` to a second function that returns `true` if the two words are anagrams, and `false` otherwise.  Print each word that is a matching anagram.

Find all words in the dictionary that are anagrams of your `String`, but with a specific character at a given position within the `String`.  Only print those anagram matches.  As a hint: you can use the anagram function you wrote in part 1 to help with this!

## Part 3: Unit Tests

Add appropriate unit tests for all non-main functions that you write, and ensure that they pass!

### Adding a File to your Project

When you save the dictionary file to your computer, you can go to NetBeans and choose the `File -> Open File` menu.  Choose the dictionary file.  If you then go to the `File -> Save As` menu, you can navigate to and double click on your project directory (this directory might be in your user home directory under a directory called `NetBeansProjects`).  After double clicking on your project directory, save your file under your project directory.  You can then open your file using the code below, and [read the file](../Activities/FileIO) as you normally would.

`File f = new File("words_alpha.txt");`

## What to Turn In

1. One exported NetBeans project ZIP (this page does not set a name, so name it clearly and use the same convention for every file you submit). Upload it once on the Canvas submission page for this lab.
2. Inside the ZIP: the Java file with your anagram and puzzle functions, and the JUnit test file.
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. The dictionary file `words_alpha.txt` is NOT included in the ZIP, because it is large. Your README says where to download it and where to save it in the project folder (your program reads it with `new File("words_alpha.txt")`).
5. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
6. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Your submissions must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**
