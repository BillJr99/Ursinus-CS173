---
layout: assignment
permalink: /Labs/Words
title: "CS173: Intro to Computer Science - Words with Classmates"


info:
  coursenum: CS173
  points: 100
  goals:
    - "To manipulate <code>String</code> variables"
  rubric:
    - weight: 14
      description: "Step 1: Choose a secret 5-letter word from the dictionary file"
      preemerging: "No secret word is chosen, or the dictionary file is not read"
      beginning: "A word is chosen but it is not read from the dictionary file, or words that are not 5 letters can be chosen"
      progressing: "The dictionary file is read one line at a time and a 5-letter word is chosen, but the random selection or the fallback to a 5-letter word at the end of the file is missing"
      proficient: "The dictionary file is read one line at a time, each exactly-5-letter word is selected with a random probability, a 5-letter word seen earlier is returned if none was selected, and the secret is converted to upper case"
    - weight: 16
      description: "Step 2: checkGuess compares a guess to the secret word"
      preemerging: "checkGuess is missing or does not compile"
      beginning: "checkGuess exists but shows the wrong marks for most letters, or ignores letter position"
      progressing: "checkGuess is right for most inputs but gets one case wrong (for example, a repeated letter or a lower-case guess)"
      proficient: "checkGuess takes the guess and secret Strings and returns a String with the correct letter in upper case for the right position, the letter in lower case for a letter elsewhere in the word, and * for a missing letter (guess SIREN against SAUCE gives S**e*)"
    - weight: 5
      description: "checkGuess result tells whether the player won"
      preemerging: "No win result is produced"
      beginning: "A win is reported but not computed from the guess"
      progressing: "The win is computed, but it returns true for a near match or false for an exact match in one case"
      proficient: "The win is true only when all 5 letters are in the correct position, and false otherwise"
    - weight: 10
      description: "Step 3: main loop allows up to 5 guesses"
      preemerging: "main does not loop or does not ask for guesses"
      beginning: "main asks for one guess only, or loops forever"
      progressing: "main loops for guesses and prints asterisks first, but does not stop at 5 guesses or does not exit early on a win"
      proficient: "main prints five asterisks, lets the player guess up to 5 times, tells the player when they win, and exits the loop early on a win"
    - weight: 6
      description: "Game settings are variables or parameters"
      preemerging: "The number of guesses, the word length and the selection probability are typed in several places as plain numbers"
      beginning: "One of the three settings is a variable and the others are typed in place"
      progressing: "Two of the three settings are variables or parameters"
      proficient: "The number of guesses, the word length and the selection probability are each a variable or function parameter, so changing one value changes the whole program"
    - weight: 16
      description: "Part 2: JUnit tests for all non-main functions"
      preemerging: "There are no unit tests, or tests were run only by printing in main"
      beginning: "Trivial tests are in a unit test framework, for example one test for one function"
      progressing: "Tests cover most functions and some boundary cases, but not all branches (for example, no test for a missing letter or a repeated letter)"
      proficient: "Every non-main function has JUnit tests covering all boundary cases and branches (all correct, none correct, wrong position, repeated letters), and all tests pass"
    - weight: 8
      description: "README answers to the written questions"
      preemerging: "The README has no answers to the bolded or listed questions"
      beginning: "The README answers fewer than half of the questions, or the answers are one-word guesses; questions: which functions you will write and the order main calls them, and which String functions help"
      progressing: "The README answers most of the questions with correct reasoning, but one is missing or incomplete; questions: which functions you will write and the order main calls them, and which String functions help"
      proficient: "The README answers every question correctly in full sentences that show your reasoning; questions: which functions you will write and the order main calls them, and which String functions help"
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted 6 or more days after the due date (after the 10 day window closed), or never submitted"
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)"
      progressing: "Submitted 1 to 2 days after the due date (10 to 20 percent late penalty)"
      proficient: "Submitted on or before the due date and time"
    - weight: 3
      description: "Submission logistics"
      preemerging: "The submission is in the wrong place or format (for example, a project folder, a screenshot, or a link instead of an exported ZIP) and cannot be opened"
      beginning: "The submission is in the right place but is not the exported project ZIP, or more than one conflicting submission was made"
      progressing: "The exported project ZIP was submitted once in the right place, with one minor issue (for example, it was exported before the README was saved, or the ZIP has a different name than the project)"
      proficient: "One exported project ZIP was submitted in the right place, it opens without errors, and it contains the saved README"
    - weight: 4
      description: "All required files included"
      preemerging: "Two or more required files are missing (for example, no README and no source file)"
      beginning: "One required file is missing, or a file is present but empty or does not open; expected: the exported project ZIP, the .java source and test files, the dictionary file as the lab directs, and the saved README"
      progressing: "Every required file is present and opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the .java source and test files, the dictionary file as the lab directs, and the saved README"
      proficient: "Every required file is present, complete and opens; expected: the exported project ZIP, the .java source and test files, the dictionary file as the lab directs, and the saved README"
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "The ZIP is mostly extra material (build output, compiled files, or several old copies of the project)"
      beginning: "The ZIP contains a large amount of extra material (for example, a build or dist folder, or several copies of the project)"
      progressing: "The ZIP contains one or two stray items (for example, a compiled .class file, IDE settings folder, or OS file such as .DS_Store)"
      proficient: "The ZIP contains only the project source, the assignment files and the README, with no build output, compiled files, IDE or OS junk, or duplicate copies"
    - weight: 3
      description: "Organization and formatting"
      preemerging: "Code is not indented or spaced consistently, and the project layout is hard to follow"
      beginning: "Indentation or spacing is inconsistent in several places, or the code is not in a logical order"
      progressing: "Indentation and spacing are consistent with a few isolated slips, and the project layout is logical"
      proficient: "Indentation and spacing are consistent throughout, blocks are in a logical order, and the project layout is clear"
    - weight: 3
      description: "Naming"
      preemerging: "Most names do not follow the course Style Guide (for example, single-letter variable names, or names that do not describe what they hold)"
      beginning: "Several names break the Style Guide, or required names given on this page are not used; the function name checkGuess is spelled exactly as given"
      progressing: "Names follow the Style Guide and the required names from this page, with one or two exceptions"
      proficient: "Every class, function and variable name follows the Style Guide (camelCase, descriptive), and every name this page requires is spelled exactly as given; the function name checkGuess is spelled exactly as given"
    - weight: 5
      description: "Documentation"
      preemerging: "There is no README and no comments or Javadoc"
      beginning: "A README or comments are present but thin: the README does not say how to run the program, or comments only restate the code"
      progressing: "The README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "The README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
  readings:
    - rtitle: "File I/O Activity and Examples"
      rlink: "../Activities/FileIO"   
    - rtitle: "String Javadoc Reference"
      rlink: "https://docs.oracle.com/en/java/javase/11/docs/api/java.base/java/lang/String.html"
  questions:
    - "What functions do you need to write to solve this problem?  Before you begin, sketch them out first on paper or in a text file, and describe which functions you would call from <code>main</code> and in what order."
    - "What <code>String</code> functions can you use to help you solve this problem more easily?"
    
tags:
  - strings
  
---

In this lab, you will manipulate `String`s by playing a game we will call "Words with Classmates" based on the [Wordle](https://web.archive.org/web/20220610050539/https://www.powerlanguage.co.uk/wordle/) game.  

## Part 1: The Program

### Step 1: Choosing a Secret 5-Letter Word from a Dictionary
We provide a [dictionary file](https://raw.githubusercontent.com/dwyl/english-words/master/words_alpha.txt) that you can download into your project and read into a series of `String` variables, one line at a time.  [Read the dictionary file](../Activities/FileIO), one line at a time, and, for each word, if it is exactly 5 letters in length, use a random number generator to flip a coin and randomly select it with some probability.  If you get to the end of the file and haven't returned a word yet, return any 5 letter word that you found.  Let's call this word your *secret word*.  You may wish to convert this `String` to an upper-case `String` to facilitate our comparisons later.

#### Adding a File to your Project

When you save the dictionary file to your computer, you can go to NetBeans and choose the `File -> Open File` menu.  Choose the dictionary file.  If you then go to the `File -> Save As` menu, you can navigate to and double click on your project directory (this directory might be in your user home directory under a directory called `NetBeansProjects`).  After double clicking on your project directory, save your file under your project directory.  You can then open your file using the code below, and [read the file](../Activities/FileIO) as you normally would.

`File f = new File("words_alpha.txt");`

### Step 2: Comparing a User-Entered Guess to the Secret Word
Print out five asterisk ("\*") characters to the screen to represent that the word has not yet been solved.  Give the player an opportunity to type in a 5-letter word as their guess.  For each letter in your guess, if the corresponding letter in the secret word is the correct letter and in the correct position in the secret word, print that correct letter to the screen in upper-case.  If the letter is in the secret word but not in the correct position as given in the guess, print this letter in lower-case.  If the letter is not in the secret word at all, print an asterisk.

Thus, if the secret word is `SAUCE`, and the user guesses `SIREN`, you would print `S**e*`, because the `S` in `SIREN` is in the correct position in the secret word `SAUCE`, but there is no `I`, `R`, or `N` in `SAUCE`, so asterisks would be printed in those positions, and the lower-case `e` gets printed in its position in the word `SIREN`, but in lower-case to indicate that it belongs somewhere else in the secret word.  

Return `true` if the user has won the game by guessing all 5 letters in the correct position, and `false` otherwise.

#### Hints about the Approach
Consider writing a function `checkGuess` that accepts a `String` parameter representing your guess, and a `String` parameter representing the secret word.  For each character, if they match, you can append that uppercase character to your result `String`.  If they don't match, check if `secret.contains(guess.substring(i, i+1))`, which will tell you if the current guess letter exists within the secret word.  Since you have already checked whether they match in the current position, you now know that the character is osmewhere in the secret word, but not in the correct position!  Output a lowercase character here.  Otherwise, you can putput an asterisk to indicate that the current guess letter isn't in the secret word.

### Step 3: Implementing the Program to Call these Functions
In `main`, allow the user to guess up to 5 times, and let the user know if they've won the game by guessing all the letters (if they win prior to making 5 guesses, you can exit the loop and the program early!).  

It is a good idea to make the number of guesses (and even the number of letters in the word) customizable in case you change your mind later.  Make sure that your parameter values (for example, 5 guesses, 5 letter words, and the probability of selecting a word from the dictionary file) are all variables or function parameters so that they can be customized easily.

## Part 2: Unit Tests

Add appropriate unit tests for all non-main functions that you write, and ensure that they pass!

## Extra Credit (10%): Color Coding the Output

Feel free to look up how to print in color - correct positions in green, incorrect positions in yellow, and missing letters in any color you'd like!

## What to Turn In

1. One exported NetBeans project ZIP, named `words-<lastname>.zip` (This page does not set a name, so use the pattern `<assignment>-<lastname>`). Upload it once on the Canvas submission page for this lab.
2. Inside the ZIP: your `.java` source file or files (with `checkGuess`) and the JUnit test file.
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. The dictionary file `words_alpha.txt` is NOT included in the ZIP, because it is large. Your README says where to download it and where to save it in the project folder.
5. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
6. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Your submissions must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**

## For Fun: Choosing the Most Informative Wordle Guess

Here is an interesting video from 3Blue1Brown describing the process by which one might select a Wordle guess that optimizes your chances of winning.  He talks about some background in Information Theory, which is a mechanism by which we can quantify how much information we get -- in other words, by how much we narrow down the possible answers given a guess.

<iframe width="560" height="315" src="https://www.youtube.com/embed/v68zYyaEmEA" title="YouTube video player" frameborder="0" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture" allowfullscreen></iframe>
