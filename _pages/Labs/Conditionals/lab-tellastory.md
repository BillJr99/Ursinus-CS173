---
layout: assignment
permalink: /Labs/TellAStory/Conditionals
title: "CS173: Intro to Computer Science - Tell a Story with Conditionals"


info:
  coursenum: CS173
  points: 100
  goals:
    - To use conditionals to solve problems enabling custom control flow
    - To read user input from the console
  rubric:
    - weight: 7
      description: "Part 1: three-way Venn diagram drawn"
      preemerging: "No Venn diagram is included"
      beginning: "A diagram is described but has fewer than three sets"
      progressing: "A three-set diagram is drawn but items are not placed in it"
      proficient: "A three-way Venn diagram of your choice is included, with its three sets named and an item for each region"
    - weight: 10
      description: "Three boolean variables for the three main sets"
      preemerging: "No boolean variables are used"
      beginning: "One or two booleans are used"
      progressing: "Three booleans are used but are not named for the sets"
      proficient: "Three boolean variables, named for the three sets of your diagram, are set by if statements"
    - weight: 14
      description: "Print where the item fits in the Venn diagram"
      preemerging: "Nothing is printed"
      beginning: "The program prints a result, but the wrong region for several cases"
      progressing: "The program prints the right region for most cases but misses one of the seven regions"
      proficient: "If/else-if or nested if statements handle all seven regions, each printing where the person, place or thing fits"
    - weight: 12
      description: "Part 2: at least three opportunities to respond"
      preemerging: "The story does not ask for input"
      beginning: "The story asks for one input"
      progressing: "The story asks twice, or asks three times but ignores one answer"
      proficient: "The story reads a response from the user at least three times with Scanner, and each response changes the output"
    - weight: 12
      description: "At least one compound or nested decision"
      preemerging: "Every decision uses a single condition"
      beginning: "A cascading if is used but not combined with an earlier event"
      progressing: "A compound or nested if is used, but it depends only on the latest answer"
      proficient: "At least one decision uses &&, ||, a nested if or a cascading if on what the user just entered and on something that happened earlier"
    - weight: 8
      description: "Story remembers earlier responses"
      preemerging: "Earlier answers are not saved"
      beginning: "Answers are saved but never used again"
      progressing: "A saved answer is used once but does not change the story"
      proficient: "At least one variable holds an earlier response and is used in a later if statement"
    - weight: 6
      description: "String comparison with equals"
      preemerging: "Strings are compared with == or not compared"
      beginning: "equals is used for one comparison and == for others"
      progressing: "equals is used everywhere, but case differences break one comparison"
      proficient: "Every String comparison uses .equals, and answers are checked in the form the story asks for"
    - weight: 6
      description: "The story runs without errors"
      preemerging: "The program does not run"
      beginning: "The program crashes on some answers"
      progressing: "The program runs for expected answers, but an unexpected answer gives no output"
      proficient: "The program runs from start to finish for every branch, with an ending for each choice"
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
      beginning: "One required file is missing, or a file is present but empty or does not open; expected: the exported project ZIP, the .java source file(s), the Venn diagram (image or document) and the saved README"
      progressing: "Every required file is present and opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the .java source file(s), the Venn diagram (image or document) and the saved README"
      proficient: "Every required file is present, complete and opens; expected: the exported project ZIP, the .java source file(s), the Venn diagram (image or document) and the saved README"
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
      beginning: "Several names break the Style Guide, or required names given on this page are not used; boolean variables are named for the Venn sets"
      progressing: "Names follow the Style Guide and the required names from this page, with one or two exceptions"
      proficient: "Every class, function and variable name follows the Style Guide (camelCase, descriptive), and every name this page requires is spelled exactly as given; boolean variables are named for the Venn sets"
    - weight: 5
      description: "Documentation"
      preemerging: "There is no README and no comments or Javadoc"
      beginning: "A README or comments are present but thin: the README does not say how to run the program, or comments only restate the code"
      progressing: "The README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "The README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
  readings:
    - rtitle: "Conditionals Activity"
      rlink: "../../Activities/Conditionals"
    
tags:
  - arrays
  - strings
  
---

In this lab, you will use conditionals to alter your program's control flow (that is, flow from one line of code to the next).  We can use `if` statements to conditionally execute code, or to make a choice between two or more pieces of code to run.  Then, you will use conditionals to create an narrate an interactive story.

## Part 1: Implementing a Venn Diagram

Begin by drawing a [three-way Venn Diagram](https://www.educationworld.com/tools_templates/D_venn3_2) of your choice.  For example, [this Venn Diagram](https://www.buzzfeed.com/tessafahey/actor-venn-diagram) sorts characters by whether they have been in the Marvel Cinematic Universe, won an academy award, and/or performed on Broadway.  Whatever you choose, make sure at least one item fits into each category.  You can draw your diagram using software like Microsoft Paint or PowerPoint, or on paper and taking a picture.  Either way, be sure to submit it with your project!

Next, write a program that implements your Venn Diagram.  That is, write a series of `if/else if/else` statements, or nested `if` statements, that sets `boolean` variables representing each of the three main quadrants of your Venn Diagram, and prints to the screen where that person/place/thing fits into your Venn Diagram based on those `if` statements.  You can number the qudrants from 1 to 7, if you like, and print which quadrant results from the three `boolean` variables.

### Hint: Nested versus Cascading `if` Staetments
If your `if` statements look like this:

```java
// this is a nested if statement
if(something) {
    if(somethingElse) {
        // do something
    }
}
```

you could also write it like this:

```java
// this is a cascading if statement
if(something && somethingElse) {
   // do something
}
```

### Hint: `else/if` Statements

You can create your own "waterfall" of `else/if` statements using a shortcut notatation for the nested and cascading `if` statements above.  For example:

<!-- run: id=cs173-lab-tellastory-1 viz=java -->
```java
double temperature = 50;

if(temperature > 90) {
  System.out.println("It's going to be hot out!");
} else if(temperature > 50) {
  System.out.println("It's going to be comfortable.");
} else if(temperature > 32) {
  System.out.println("It's above freezing!");
} else {
  System.out.println("It's freezing out!");
}
```
[Visualize this example](https://billjr99.github.io/Ursinus-CS173/viz/#cs173-lab-tellastory-1) <!-- code-viz link -->

### Hint: Automatically Formatting Your Code

Using NetBeans, you can automatically format your code by going to the `Source` menu and choosing `Format`.  This will automatically align your curly braces and indent your code appropriately.  Please feel free to use this early and often as you write your code!

## Part 2: Using Conditionals to Tell a Story

Using `if` and `if/else` statements, write a program to tell an interactive story.  You can ask the user questions and have them enter their answer.  Depending on what they say, you can print one message or another in response to them.  You can be creative here!  Whatever you decide, your story should have **at least three opportunities** to enter a response (this could be a choice to walk from one room to another in your story, or to pick up an object, or to talk with someone, or take some action, *etc*).  At least once, your story should make a decision based on what the user just entered, and something else that has happened along the way.  In other words, you should have at least one compound `if` statement (using an `&&` or an `||`, a nested `if` statement, or a cascading `if` statement in your story.

### Hint: Reading User Input

Did you know that you can read values from the console window into variables?  You can read in all kinds of data types (numbers, text, and so on), which we'll explore later.  For now, here's how you can read in a `String` that the user can type in:

```java
// add this to the top of your program, under the line that starts with the word "package"
// import java.util.Scanner;

// and you can do this in main():
Scanner input = new Scanner(System.in);

System.out.println("What is your name?");
// this next line will pause to allow the user to type in something in the console window
// and whatever they type will go into the name variable when they hit <enter>!
String name = input.nextLine(); 

System.out.println("Your name is: " + name);
```

### Hint: Checking String Equality
To check if two `String`s are equal, you can do this:

```java
String str1 = "some string";
String str2 = "some other string";


// if they're equal
if(str1.equals(str2)) {

}

// if they're not equal
if(!str1.equals(str2)) {

}
```

For example:

```java
// add this to the top of your program, under the line that starts with the word "package"
// import java.util.Scanner;

// and you can do this in main():
Scanner input = new Scanner(System.in);

System.out.println("What is your name?");
// this next line will pause to allow the user to type in something in the console window
// and whatever they type will go into the name variable when they hit <enter>!
String name = input.nextLine();

if(name.equals("Bill")) {
    System.out.println("Hi, Bill!");
}
```

### What to Do: Make an Interesting Story

You can add some depth to your story by setting a variable or two depending on the user's responses to your questions.  You can use those variables in `if` statements later, which will make it seem as though your story "remembered" the user's responses!

```java
// add this to the top of your program, under the line that starts with the word "package"
// import java.util.Scanner;

// and you can do all of the following inside your main() function, as usual:
Scanner input = new Scanner(System.in); // this is only needed once!

System.out.println("What is your name?");
// this next line will pause to allow the user to type in something in the console window
// and whatever they type will go into the name variable when they hit <enter>!
String name = input.nextLine();

// Assume isBill is false, and then we can set it to true conditionally (if name is "Bill").
boolean isBill = false; // declare this in main, outside of your if statements
if(name.equals("Bill")) {
    isBill = true; // you can change the value within your if statements
}

// later on...

if(isBill) {
    // do you remember what the \' does in the printed String below?
    System.out.println("Earlier, you said your name is Bill!  It\'s nice to meet you."); 
}
```

## Extra Credit (Up to 10%): Best Story Competition
Creativity is encouraged, but not required for a grade!  Let me know in your documentation if you'd like to demo your story to the class - I hope you do!  You will receive 5% extra credit for entering your submission, and the class will vote on their favorite story (the winner will receive an additional 5% extra credit).

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide]({{ site.baseurl }}/Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial]({{ site.baseurl }}/Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**
