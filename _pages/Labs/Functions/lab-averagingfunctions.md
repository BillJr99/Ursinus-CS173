---
layout: assignment
permalink: /Labs/AverageFunction
title: "CS173: Intro to Computer Science - Averaging Functions"


info:
  coursenum: CS173
  points: 100
  goals:
    - To develop functions to abstract program concepts
  rubric:
    - weight: 6
      description: "Part 1: example grades and weights"
      preemerging: "No grades are used"
      beginning: "Grades are used but the weights are not 60 percent and 40 percent"
      progressing: "The right weights are used but only one component is shown"
      proficient: "Example assignment and lab grades are in variables, and 60 percent and 40 percent are the weights"
    - weight: 10
      description: "computeEqualAverage(double, double, double) returns the average"
      preemerging: "The function is missing"
      beginning: "The function exists but with the wrong parameters or return type"
      progressing: "The function is right for most inputs but divides by an integer or gives a wrong value in one case"
      proficient: "The function takes three doubles, returns a double, and gives about 76.667 for 60, 90, 80 and about 83.333 for 80, 90, 80"
    - weight: 12
      description: "computeWeightedAverage with four double parameters"
      preemerging: "The function is missing"
      beginning: "The function exists but with the wrong parameters, or does not use weights"
      progressing: "The function multiplies each grade by its weight and sums them with a minor error"
      proficient: "The function takes two averages and two weights, returns the weighted sum, and gives about 79.333 for 76.667 at 0.6 and 83.333 at 0.4"
    - weight: 7
      description: "Weights that do not sum to 100 percent return -1"
      preemerging: "There is no weight check"
      beginning: "A check exists but the threshold is wrong"
      progressing: "The check works for sums that are too large but not too small, or the reverse"
      proficient: "The function returns -1 when the weights sum to less than 0.99 or more than 1.01"
    - weight: 8
      description: "main calls the functions to compute the final grade"
      preemerging: "main does not call the functions"
      beginning: "main repeats the arithmetic instead of calling a function"
      progressing: "main calls the functions but passes the wrong arguments for one call"
      proficient: "main calls computeEqualAverage once for assignments and once for labs, passes those results and the weights to computeWeightedAverage, and prints the final grade"
    - weight: 12
      description: "computeAverage with 3 grades and 3 weights"
      preemerging: "The function is missing"
      beginning: "The function exists but has the wrong number of parameters"
      progressing: "The function has six parameters, but the formula is wrong in one case"
      proficient: "computeAverage takes 3 grade and 3 weight doubles, returns the weighted sum, and works for any weights"
    - weight: 10
      description: "Replace both earlier calls with computeAverage"
      preemerging: "The earlier functions are still used"
      beginning: "One earlier call is replaced"
      progressing: "Both calls are replaced, but the equal-average weights are not equal"
      proficient: "The weighted call and the equal-average call both use computeAverage, and equal weights (one third each) give the equal average"
    - weight: 10
      description: "Javadoc comment on every function"
      preemerging: "There are no Javadoc comments"
      beginning: "Some functions have a Javadoc comment"
      progressing: "Every function has a Javadoc comment, but @param or @return lines are missing"
      proficient: "Every function has a /** */ Javadoc comment describing it, with a @param line per parameter and a @return line"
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
      beginning: "Several names break the Style Guide, or required names given on this page are not used; the function names computeEqualAverage, computeWeightedAverage and computeAverage are spelled exactly as given"
      progressing: "Names follow the Style Guide and the required names from this page, with one or two exceptions"
      proficient: "Every class, function and variable name follows the Style Guide (camelCase, descriptive), and every name this page requires is spelled exactly as given; the function names computeEqualAverage, computeWeightedAverage and computeAverage are spelled exactly as given"
    - weight: 5
      description: "Documentation"
      preemerging: "There is no README and no comments or Javadoc"
      beginning: "A README or comments are present but thin: the README does not say how to run the program, or comments only restate the code"
      progressing: "The README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "The README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
  readings:
    - rtitle: "Functions Activity"
      rlink: "../Activities/Functions"  
      
tags:
  - functions
  
---

In this lab, you will develop and use functions to modularize and re-use your code.  

## Background

Consider the [grading table of our course syllabus](../#grading).  It lists grading weights for each component of the course (for example, programming assignments).  To compute your course grade, you would first average all your programming assignment grades together, and all the other grade component averages.  To compute the assignment average <span>\\(\mu_{x}\\)</span>, take the sum of each of your <span>\\(n\\)</span> assignment scores <span>\\(x_{i}\\)</span>, and divide by the number of assignments, as follows:

<br><span>\\(\mu_{x} = \frac{\sum\limits_{i=1}^{n} x_{i}}{n}\\)</span><br>

For example, suppose your assignment grades are 100, 75, and 80.  Your average assignment grade is the equally-weighted average:

<div align="center">
<br><span>\((1.0 + 0.75 + 0.80) / 3 = ((1.0 * 0.333) + (0.75 * 0.333) + (0.80 * 0.333)) = 0.85\)</span> (or 85%)<br>
</div>

**Note that I converted each grade to a `double`; I did this by dividing each one by 100.0.  This ensures that I am using floating point division throughout my program, and not integer division, in my calculations!  I suggest you do this as well.  Before you `return` your result, you can multiply by 100.0 again so that your grade is on a scale from 0 to 100.**

Then, those averages are averaged - but not equally.  The weighted average is computed by multiplying each of your component averages by a weight <span>\\(w_{i}\\)</span>, given by the syllabus (for example, a 50% weight would be computed as 0.5 for that corresponding <span>\\(w_{i}\\)</span>):

<br><span>\\(\mu_{x} = \sum\limits_{i=1}^{n} w_{i} x_{i}\\)</span><br>

This is actually the same as the standard equally-weighted average, where <span>\\(w_{i}\\)</span> is <span>\\(\frac{1}{n}\\)</span>, giving equal weight to all the components.

For example, suppose assignments had a weight of 40%, and labs had a weight of 60%.  If your overall assignment grade is an 80%, and your overall lab grade is a 90%, your grade formula would be:

<div align="center">
<br><span>\(0.4 \times 0.8 + 0.6 \times 0.9 = 0.32 + 0.54 = 0.86\)</span> (or 86%)<br>
</div>

## Part 1: Computing a Course Grade from a Weighted Average

In this lab, you will create a program that assigns variable values to labs, assignments, etc., according to the syllabus grade breakdown.  Then, you will compute your average lab grade, average assignment grade, etc., using equal weighted averaging (by adding up all the grades and dividing by the number of grades).  Then, you will take those computed averages, and compute a **weighted average** of them, using a weighted average (by multiplying each score by the weight of that score, and adding those products together).  You will print out your final grade.  

**You can make up grades for these as an example, and it is fine to only consider labs and assignments.  Use a 60% weight for assignments and a 40% weight for labs (these are not the actual weights in our course, but will be fine for an example!).**

It is nice to be able to compute these averages without having to do so by hand, but you probably noticed how tedious is was to copy and paste, or re-write, your averaging code over and over again!  We can use functions to reduce this workload.

### Computing an Equally-Weighted Average of Individual Grades
Write a function `computeEqualAverage` that returns a `double`, and accepts `double`s for your individual grades.  Modify your program so that you replace your equal-weight averaging with calls to this function.  Pass your individual grades as parameters to this function.  For this example, let's suppose you have three grades to compute (and, thus, three `double` parameters to this function).  This function adds up the grades and divides by the number of grades.

This function goes outside of your `main()` function, but inside of your class curly braces, and will look like this:

```java
public static double computeEqualAverage(double grade1, double grade2, double grade3) {
    // compute the average of grade1, grade2, grade3 here, and return that value
}
```

Your formula should look something like this:

<div align="center">
<br><span>\((grade1 + grade2 + grade3) / 3.0\)</span><br>
</div>

### Computing a Weighted Average of these Averages
Now, write a function `computeWeightedAverage` that also returns a `double`, and accepts `double`s for your course averages as well as the weights (since there is a lab average and an assignment average, and each has a weight, you should have four `double` parameters to this function).  This function multiplies each grade by its corresponding weight, and adds the resulting products together.  Your formula should look something like this:

<div align="center">
<br><span>\(weight1 \times grade1 + weight2 \times grade2\)</span><br>
</div>

Your weights should add up to 100%, and it would be good to verify this.  If the sum of your weights is smaller than 0.99 or greater than 1.01, return -1 for the average.

### Putting it all Together: Calling these Functions to Compute a Course Final Grade
Finally, write the body of your `main()` function to call the equal average function twice (once for assignments and once for labs), and then to pass those results as parameters to a call to the weight average function.  Specifically, you can call the `computeEqualAverage` function to obtain your assignment average and to obtain your lab average, and then call `computeWeightedAverage` to weight them.  For example, once your two functions (`computeEqualAverage` and `computeWeightedAverage`) are written, you could call them as follows:

```java
// suppose our assignment grades were 60, 90, and 80: you should get approximately 76.667 as the average
double assignmentAverage = computeEqualAverage(60, 90, 80); 

// suppose the lab grades were 80, 90, and 80: you should get approximately 83.333 as the average
double labAverage = computeEqualAverage(80, 90, 80); 

// the assignment weight is 60% and the lab weight is 40%.  You should get approximately 79.333 as the total grade.
double finalGrade = computeWeightedAverage(assignmentAverage, 0.6, labAverage, 0.4); 
```

## Merging the Averaging Functions into a Generalized Function
This program should be much shorter than if you had duplicated all the code to compute these averages!  However, there is still some redundancy.  The two average functions are still essentially the same algorithm and perhaps essentially the same code.

Write a function called `computeAverage` that returns a `double` and accepts the individual values as parameters, like the others.  This time, add individual `double` paramters for the weights.  You will have a total of 6 parameters: 3 grade parameters, and 3 weight parameters.  Replace your call to `computeWeightedAverage` with a call to this function, passing the appropriate weights.  If you are only using assignments and labs for your averages, you will only have four values to pass to `comptueAverage` rather than 6.  You can pass 0 for the third grade and weight parameter, which will give the last zero a weight of 0, having no effect.

Finally, replace your call to `computeEqualAverage` with a call to `computeAverage`, passing the appropriate weights there as well (what should the weights be when computing an equal-weight average?  **Hint**: the three weights should be the same!).

## Commenting Your Code
It is important to comment your code so that your users (and you!) will easily see how to use the functions that you've written.  After all, part of the purpose of writing modular code like functions is that you can re-use your code later!  In practice, it is common to share code with peers and the general public as well.  The [Style Guide](../Style-Guide#documentationmethods) describes a best practice for documenting functions: there is a standard format called [Javadoc](https://www.oracle.com/technical-resources/articles/java/javadoc-tool.html), in which each function has a comment at the top that describes the function's behavior, its inputs, and its return value.  This is a nice place to put any assumptions you've made about your code, too - for example, that your weights should add up to 1.  

You can create a Javadoc comment for a function very easily -- click on the blank line above one of your functions, type `/**`, and hit enter.  It will automatically fill in a template that you can type your details into, including a line for each parameter and the return value.  Write a Javadoc for each function you've written in this lab.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**