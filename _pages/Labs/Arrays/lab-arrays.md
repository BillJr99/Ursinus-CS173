---
layout: assignment
permalink: /Labs/ArrayAveraging
title: "CS173: Intro to Computer Science - Array Averaging"


info:
  coursenum: CS173
  points: 100
  goals:
    - To use arrays to store collections of values
  rubric:
    - weight: 8
      description: "Grade values stored in arrays by syllabus component"
      preemerging: "No grade values are stored, or they are stored in separate unrelated variables"
      beginning: "Grades are in arrays for only one component, or the components do not match the syllabus grade breakdown"
      progressing: "Grades are in arrays for each component, but one component from the syllabus grade breakdown is missing or mislabeled"
      proficient: "Each syllabus component (for example, labs and assignments) has its own pre-initialized double[] of grades, matching the syllabus grade breakdown"
    - weight: 14
      description: "Function computeEqualAverage accepts a double[] and returns the equal-weighted average"
      preemerging: "The function is missing or does not compile"
      beginning: "The function exists but does not take a double[] or does not return a double, or returns a wrong value on simple input such as {90, 100, 80}"
      progressing: "The function returns the right average on the sample arrays but depends on the array having exactly three items"
      proficient: "The function takes a double[], returns a double, and gives 90.0 for {90, 100, 80} and the right average for arrays of any length"
    - weight: 10
      description: "Averages collected in an array of course averages"
      preemerging: "The equal averages are not collected in an array"
      beginning: "The averages are printed or stored in separate variables, not in an array"
      progressing: "The averages array is filled by calls to computeEqualAverage but is sized or indexed incorrectly for one entry"
      proficient: "A double[] for the course averages is created with one slot per component, and each slot holds the result of a call to computeEqualAverage"
    - weight: 14
      description: "Function computeWeightedAverage accepts the averages array and a weights array"
      preemerging: "The function is missing or does not compile"
      beginning: "The function exists but takes the wrong parameters, or ignores the weights"
      progressing: "The function multiplies each average by its weight and sums them, with a minor error (for example, mismatched indexes or weights not as fractions)"
      proficient: "The function takes the averages array and the weights array, returns the sum of weight times average as a double, and gives the right value on a hand-checked example"
    - weight: 10
      description: "Weights array and final grade printed"
      preemerging: "No weights array is used and no final grade is printed"
      beginning: "A final grade is printed but the weights do not follow the syllabus grading table"
      progressing: "The final grade is printed with weights from the syllabus, but the weights do not sum to 100 percent or the output is unlabeled"
      proficient: "The weights array uses the syllabus grading weights (summing to 1.0), and the program prints a clearly labeled final grade"
    - weight: 9
      description: "Works for any number of grades"
      preemerging: "The program only works on one hard-coded input"
      beginning: "The code uses a fixed count (such as dividing by 3) that breaks when a grade is added"
      progressing: "Loops use the array length for the averages but one place still uses a fixed count"
      proficient: "No fixed counts remain: every loop and divisor uses the array length, so adding or removing a grade still gives the right answer"
    - weight: 10
      description: "Program tested with several inputs"
      preemerging: "No evidence of testing"
      beginning: "The program was run once, and the README does not describe testing"
      progressing: "The README describes tests with two inputs but does not say what was expected"
      proficient: "The README describes several different inputs (including different array lengths), the expected answer for each and the result you saw"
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
      beginning: "One required file is missing, or a file is present but empty or does not open; expected: the exported project ZIP, the .java source file(s) and the saved README"
      progressing: "Every required file is present and opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the .java source file(s) and the saved README"
      proficient: "Every required file is present, complete and opens; expected: the exported project ZIP, the .java source file(s) and the saved README"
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
      beginning: "Several names break the Style Guide, or required names given on this page are not used; the function names computeEqualAverage and computeWeightedAverage are spelled exactly as given"
      progressing: "Names follow the Style Guide and the required names from this page, with one or two exceptions"
      proficient: "Every class, function and variable name follows the Style Guide (camelCase, descriptive), and every name this page requires is spelled exactly as given; the function names computeEqualAverage and computeWeightedAverage are spelled exactly as given"
    - weight: 5
      description: "Documentation"
      preemerging: "There is no README and no comments or Javadoc"
      beginning: "A README or comments are present but thin: the README does not say how to run the program, or comments only restate the code"
      progressing: "The README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "The README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
  readings:
    - rtitle: "Functions Activity"
      rlink: "../Activities/Functions"  
    - rtitle: "Conditionals Activity"
      rlink: "../Activities/Conditionals"  
    - rtitle: "Arrays Activity"
      rlink: "../Activities/Arrays"        

tags:
  - functions
  - conditionals
  - arrays
  
---

In this lab, you will develop and use arrays to simplify your computation over collections of data, so that you do not need to know how many data elements you are working with in order to develop a generalized algorithm.  

Consider the [grading table of our course syllabus](../#grading).  It lists grading weights for each component of the course (for example, programming assignments).  To compute your course grade, you would first average all your programming assignment grades together, and all the other grade component averages.  To compute the assignment average <span>\\(\mu_{x}\\)</span>, take the sum of each of your <span>\\(n\\)</span> assignment scores <span>\\(x_{i}\\)</span>, and divide by the number of assignments, as follows:

<br><span>\\(\mu_{x} = \frac{\sum\limits_{i=1}{n} x_{i}}{n}\\)</span><br>

Then, those averages are averaged - but not equally.  The weighted average is computed by multiplying each of your component averages by a weight <span>\\(w_{i}\\)</span>, given by the syllabus (for example, a 50% weight would be computed as 0.5 for that corresponding <span>\\(w_{i}\\)</span>):

<br><span>\\(\mu_{x} = \sum\limits_{i=1}{n} w_{i} \times x_{i}\\)</span><br>

This is actually the same as the standard equally-weighted average, where <span>\\(w_{i}\\)</span> is <span>\\(\frac{1}{n}\\)</span>, giving equal weight to all the components.

Create a program that assigns variable values to labs, assignments, etc., according to the syllabus grade breakdown.  Compute your average lab grade, average assignment grade, etc., using equal weighted averaging.

Then, take those computed averages, and compute a **weighted average** of them, using the weights in the syllabus.  Print out your final grade.

It is nice to be able to compute these averages without having to do so by hand, but you probably noticed how tedious is was to copy and paste, or re-write, your averaging code over and over again!  We can use functions to reduce this workload.

## Part 1: Equal Averages
Write a function `computeEqualAverage` that returns a `double`, and accepts an array of `double` for your individual grades.  Modify your program so that you replace your equal-weight averaging with calls to this function.  Pass your individual grades as an array parameter to this function.

Each time you return an equal average (for example, the equal average of your lab grades, the equal average of your assignment grades, and so on), insert those into an array called `courseAverages` that you will pass to `computeWeightedAverage` later.  You can create an array of a certain size like this in your `main()` function, and each of these will hold the result of one of your calls to `computeEqualAverage`:

`double[] averages = new double[4];`

where you know up-front that you will store 4 averages (for example, assignments, labs, projects, and attendance).  You have to specify how many elements you are storing up-front for now (we will improve upon this again later!).

Each time you call `computeEqualAverage`, store the result in one of these elements (for example, `averages[0] = computeEqualAverage(grades);` where `grades` is a `double[]`, an array of `double` values representing your collection of individual grades: `double[] grades`).

You can create a pre-initialized array of grades like this:

```java
double[] assignmentGrades = {90, 100, 80};
double[] labGrades = {95, 100, 85};
```

You can pass each of these to calls to `computeEqualAverage`, and assign the result to each index of `averages`, for example:

```java
averages[0] = computeEqualAverage(assignmentGrades);
// ... and so on
```

## Part 2: Weighted Averages
Now, write a function `computeWeightedAverage` that also returns a `double`, and accepts an array of `double` for your course averages, and an additional array of `double` to represent the weights.  Call this function passing the average array and a weights array as parameters.

## What to Turn In

1. One exported NetBeans project ZIP, named `arrays-<lastname>.zip` (This page does not set a name, so use the pattern `<assignment>-<lastname>`). Upload it once on the Canvas submission page for this lab.
2. Inside the ZIP: your `.java` source file or files (with `computeEqualAverage` and `computeWeightedAverage`).
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
5. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Your submissions must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**
