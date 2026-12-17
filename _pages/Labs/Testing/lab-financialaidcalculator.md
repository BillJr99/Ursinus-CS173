---
layout: assignment
permalink: /Labs/FinancialAidCalculator
title: "CS173: Intro to Computer Science - Financial Aid Calculator"


info:
  coursenum: CS173
  points: 100
  goals:
    - To implement an arithmetic expression into executable code
    - To map variables to expression parameters
    - To identify and implement appropriate unit test cases
  rubric:
    - weight: 8
      description: "Part 1: prompt for income and number of children"
      preemerging: "There is no input"
      beginning: "Only one value is read, or the wrong type is read"
      progressing: "Both values are read, but a prompt is missing or the result is not printed"
      proficient: "main prompts with Scanner for income (nextDouble) and number of children (nextInt), calls computeAssistance, and prints the result"
    - weight: 6
      description: "computeAssistance(double income, int numKids) signature and structure"
      preemerging: "The method is missing"
      beginning: "The method exists but with the wrong signature or prints inside"
      progressing: "The method has the right signature and returns a value, but has several return statements or prints"
      proficient: "The method is public static double computeAssistance(double income, int numKids), prints nothing, and returns assistanceAmount with one return"
    - weight: 4
      description: "Income over $40,000 gets no aid"
      preemerging: "The case is not handled"
      beginning: "The case gives aid"
      progressing: "The case works but treats $40,000 itself wrongly"
      proficient: "Incomes above $40,000 return 0"
    - weight: 8
      description: "Income $30,000 to $40,000 (inclusive)"
      preemerging: "The case is not handled"
      beginning: "The case is handled for one child count only"
      progressing: "The case handles both rules, but a boundary ($30,000 or $40,000) is wrong"
      proficient: "Three or more children get $1,000 each and two or fewer get $500 each, with $30,000 and $40,000 included"
    - weight: 10
      description: "Income $20,000 to under $30,000"
      preemerging: "The case is not handled"
      beginning: "Only one of the three rules works"
      progressing: "Two rules work, or all work except at $20,000 or the one-child case"
      proficient: "Two or more children get $1,500 each, exactly one child gets $2,000 in total (using ==), no children gets $0, and $30,000 is excluded"
    - weight: 4
      description: "Income under $20,000"
      preemerging: "The case is not handled"
      beginning: "The case returns a wrong amount"
      progressing: "The case is right except at the boundary"
      proficient: "Incomes under $20,000 return $2,100 per child"
    - weight: 5
      description: "Negative children do not give negative aid"
      preemerging: "Negative values give negative aid"
      beginning: "The case is noticed but not handled"
      progressing: "The case is handled in some income ranges"
      proficient: "A negative number of children never gives a negative aid amount in any income range"
    - weight: 6
      description: "README lists the tests before writing them"
      preemerging: "There is no test list"
      beginning: "The list is short and covers one rule"
      progressing: "The list covers all rules but not boundaries or error values"
      proficient: "The README lists, before the tests, a test for every rule, every boundary and error values such as negative income or children"
    - weight: 15
      description: "Part 3: unit tests cover every block"
      preemerging: "No unit tests are submitted"
      beginning: "Only the two provided tests are present"
      progressing: "Several tests are added but some if or else blocks are not tested"
      proficient: "JUnit 4 tests exercise every if and else block, including boundary values, using assertEquals with a 0.0 tolerance, and all pass"
    - weight: 5
      description: "Fixing bugs with tests and the debugger"
      preemerging: "The README says nothing about this step"
      beginning: "A bug was introduced but not described"
      progressing: "The bug and the failing test are described, but the debugger step is not"
      proficient: "The README describes an error you introduced, the failing test, and how you used a breakpoint and the debugger to find and fix it"
    - weight: 4
      description: "README answers to the written questions"
      preemerging: "The README has no answers to the bolded or listed questions"
      beginning: "The README answers fewer than half of the questions, or the answers are one-word guesses; questions: the aid for a $35,000 household with one child, the questions you asked to choose the rule and how you computed the amount"
      progressing: "The README answers most of the questions with correct reasoning, but one is missing or incomplete; questions: the aid for a $35,000 household with one child, the questions you asked to choose the rule and how you computed the amount"
      proficient: "The README answers every question correctly in full sentences that show your reasoning; questions: the aid for a $35,000 household with one child, the questions you asked to choose the rule and how you computed the amount"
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
      beginning: "One required file is missing, or a file is present but empty or does not open; expected: the exported project ZIP, the .java source file, the JUnit test file and the saved README"
      progressing: "Every required file is present and opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the .java source file, the JUnit test file and the saved README"
      proficient: "Every required file is present, complete and opens; expected: the exported project ZIP, the .java source file, the JUnit test file and the saved README"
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
      beginning: "Several names break the Style Guide, or required names given on this page are not used; the method name computeAssistance is spelled exactly as given"
      progressing: "Names follow the Style Guide and the required names from this page, with one or two exceptions"
      proficient: "Every class, function and variable name follows the Style Guide (camelCase, descriptive), and every name this page requires is spelled exactly as given; the method name computeAssistance is spelled exactly as given"
    - weight: 5
      description: "Documentation"
      preemerging: "There is no README and no comments or Javadoc"
      beginning: "A README or comments are present but thin: the README does not say how to run the program, or comments only restate the code"
      progressing: "The README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "The README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
  readings:
    - rtitle: "Expressions Activity"
      rlink: "../Activities/Expressions"  
    - rtitle: "Boolean Expressions Activity"
      rlink: "../Activities/Boolean"      
    - rtitle: "Conditionals Activity"
      rlink: "../Activities/Conditionals"  
    - rtitle: "Unit Testing Tutorial"
      rlink: "../NetBeans/JUnit"
    - rtitle: "Unit Testing Video Walkthrough"
      rlink: "../Modules/Testing/Module"
  questions:
    - "On paper, how much financial aid would a household receive if their income is $35,000 with one child?  What questions did you have to ask to determine which rule to apply, and how did you compute the amount once you had the correct rule?"      

tags:
  - testing
  - conditionals
  
---

In this lab \[[^1]\], you will practice with `if` statements and `if`/`else` statements, as well as with unit tests with JUnit. It will also serve as practice writing and calling functions (also known as "methods").

A non-governmental organization got a large donation to help families in need, but they have so many families to help that they need a program to help automate calculating the amount of financial assistance for each family. The amount of aid depends both on the annual household income and the number of children in the family. The rules are as follows:

- If the annual household income is greater than $40,000, then no aid is provided.
- If the annual household income is between $30,000 (inclusive) and $40,000 (inclusive), then apply the following rules:
    - If the household has three or more children, provide $1,000 per child.
    - If the household has two or fewer children, provide $500 per child.
- If the annual household income is from $20,000 (inclusive) to $30,000 (not inclusive), then apply the following rules:
    - If the household has at least two children, then provide $1,500 per child.
    - If the household has only one child (don't forget to use `==` for this!), then provide $2,000 total.
    - If the household has no children, then no aid is provided.
- If the annual household income is less than $20,000, then provide $2,100 per child.

**Hint**: remember that numeric values in Java do not include the commas; these are only there for your reading convenience!  Also, make sure you don't return a negative value for aid if someone mistakenly reports a negative number of children (how can you check for this, and what should you calculate as the aid amount instead?)!

## Part 1: Soliciting User Input (15% of the Implementation Grade)

Create a new NetBeans project as usual.  In `main()`, complete an input prompt asking the user to input an integer representing the number of kids who need assistance (this is by far the quicker part).  You will pass these values to your `computeAssitance` function, and print the resulting financial assistance returned by `computeAssistance`.  Here is a [guide](https://www.w3schools.com/java/java_user_input.asp) on reading user input - consider the `nextDouble()` function which will read a number from the user keyboard and return a `double` variable for you to use, and the `nextInt()` function which returns an `int`.  For example:

```java
// don't forget to import java.util.Scanner; at the top (under the package line!)

// all the code below goes in your main() function

Scanner myScanner = new Scanner(System.in);

System.out.println("Enter Annual Income:");
double income = myScanner.nextDouble();
// do this again using nextInt() for numKids, which will be an int variable

// then, call your computeAssistance function, get the result, and print it!
```

## Part 2: Financial Assistance Calculator (85% of the Implementation Grade)

Create a method `double computeAssistance(double income, int numKids)`.  This function will go inside your class, along with your `main()` function.  Fill in the method that computes the proper amount of assistance, following the rules above.

Do not print anything in this function!  I suggest calculating the value of `assistanceAmount` in each `if` statement, and then you can use one single `return` statement at the bottom of the function to return that value.  See this example for the general layout.  You can print the result in your `main` function instead, and that way, you only have to write one print statement for the whole program.

```java
/** Compute the amount of financial assistance given to a family, 
 * given their income and number of children.
 * @param income The annual family income
 * @param numKids The number of children in the family
 * @return The amount of financial assistance in dollars and cents (a double)
 */
public static double computeAssistance(double income, int numKids) {
    double assistanceAmount = 0.0; // We'll start with $0 assistance as a placeholder value
    
    // Your code goes here; update assistanceAmount to the correct value according to the rules above
    // You can just update assistanceAmount inside the if statements, since we declared it at the top of this function.
    
    return assistanceAmount;
}
```

### Hints

It is possible to do this assignment with a single stream of `if`/`else` blocks that use boolean expressions, but you may instead want to do it with nested if statements in some of them (it's your choice). Recall that a nested if statement is a statement such as the following:

```java
if (a > b) {
    // Outer block
    if (c > d) {
        // Inner block 1
    }
    else {
        // Inner block 2
    }
} else {
    // Inner block 3
}
```

In this example, we don't even check `c > d` unless `a > b` passes. Just for contrast, the way to get to inner block 1 without nested if statements is with a boolean expression:

```java
if (a > b && c > d) {
    // Inner block 1
} else if(a > b) {
   // Inner block 2
} else {
   // Inner block 3
}
```

## Part 3: Unit Tests

Coming up with proper test cases is an important part of software engineering that, when done properly, saves everyone a huge headache. Good software testing frameworks allow the programmer to write a whole battery of tests that get applied every time the code is changed so that they don't have to manually input all of the tests every time.  In NetBeans, we have access to one such test framework known as JUnit, which runs a battery of tests completely separately from the main function.  You can create a test suite [in NetBeans](https://netbeans.apache.org/tutorial/main/kb/docs/java/junit-intro/#Exercise_30) and write your tests there. 

**Before you begin, list the tests you'll need to write, and incldue this list in your README.  Specifically, which unit tests are needed to test all rules, including boundary cases and potential error values like a negative number of children or income?**

### Creating Unit Tests

Here is a guide on [creating unit tests in NetBeans using JUnit](../NetBeans/JUnit).  Follow it first to create a unit test class with functions to test your program.  You don't have to enter the code that you see there - that's for a test project that the tutorial walks through; instead, we'll give you test case code to use below right here on this lab page.

### Running Unit Tests

**To run the unit tests, right click on this unit test file (this is not the main class file that you normally edit in your project, but rather the unit test class file that you just created above!), and select `Test File`, as shown below (it may be called `Run File` as well, which is also fine!).**

![Running a Unit Test in NetBeans](../images/lab-financialaidcalculator/RunUnitTest.png)

The results of all of the tests will be shown in the console. For instance, for the default skeleton code, I provided two tests, and one of them fails:

![Viewing the Results of Running a Unit Test in NetBeans](../images/lab-financialaidcalculator/TestResults.png)

The reason for this behavior is as follows. By default, the code returns a "placeholder value" of $0.0 for all income levels and number of children. The first test has a high income that should receive zero aid, so this passes just fine. However, the second case has a mid level income of $35,000 with 5 kids, that should receive a total of $5,000 in aid by the rules above. In this case, the placeholder value of $0.0 is definitely not correct, so this second test will fail until you update your code.

The `assertEquals` functions takes three parameters: the expected answer, the actual answer from running the funciton, and a tolerance (how close you must get to the answer to be correct).  We want to be exact, so a third parameter of `0.0` is appropriate here.

**Note**: You may need to replace your import lines, if you see the word `jupiter` in them.  You can specify `JUnit 4` in the `Create/Update Tests` window when you create your tests (it's ok to re-create them if needed), and then delete the imports in your test file and replace them with these instead, if so:

```java
import org.junit.Test;
import static org.junit.Assert.*;
```

To get full credit for this part of the assignment, **you must create enough unit tests so that every block of code you write is covered by at least one test**. In other words, every `if` and `else` statement should be tested by at least one of your test cases, so create a `@Test` function with sample values that exercise every part of your code.  

If there is a `testMain` test, you can remove that.  It is only necessary to test the `computeAssistance` function, since `main` just obtains user input and then passes them to the `computeAssistance` function.  So these tests automatically run your function for you without asking for input!

The reference solution has 6 test cases, including the first two that are provided. The easiest way to create a new test case is to simply copy and paste the code for a test case that's already there (starting with `@Test` and continuing through the end curly brace `}` ) and to rename it and update the test values. **It is recommended that you do this as you are going along.** This will really help you when debugging, and it's a lot easier than inputting values into the console over and over again.

### Fixing Bugs with Unit Testing and the Debugger
Introduce an error into your program on purpose (like a mistake in the assistance amount formula).  Re-run your unit tests and see that at least one fails!  To fix it, set a breakpoint in your assistance function, and debug the proejct.  Type in your own values and step through to see where the bug occurs.  Fix it again, re-run your unit tests (and ensure they pass!), and describe what you did in your README.

## Extra Credit (10%)

Print the money with commas in appropriate spots. For example, print $12,000 instead of $12000. You can assume that the amount of aid is less than a million dollars, so that you will need at most one comma.  You may find [this guide](https://www.cs.colostate.edu/~cs160/.Summer16/resources/Java_printf_method_quick_reference.pdf) helpful, using a function called `System.out.printf`.

## What to Turn In

1. One exported NetBeans project ZIP, named `financialaid-<lastname>.zip` (This page does not set a name, so use the pattern `<assignment>-<lastname>`). Upload it once on the Canvas submission page for this lab.
2. Inside the ZIP: your `.java` source file (with `computeAssistance`) and your JUnit test file.
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
5. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Your submissions must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/) and [Prof. Ann Marie Schilling](https://web.archive.org/web/20220815213157/https://www.ursinus.edu/live/profiles/133-ann-marie-v-schilling)
