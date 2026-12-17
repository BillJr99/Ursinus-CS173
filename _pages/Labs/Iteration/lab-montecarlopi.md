---
layout: assignment
permalink: /Labs/MonteCarloPi
title: "CS173: Intro to Computer Science - Estimating Pi with Monte Carlo Simulation"


info:
  coursenum: CS173
  points: 100
  goals:
    - To use iteration to solve problems while avoiding the need to write duplicate code
  rubric:
    - weight: 6
      description: "README answers the area question (square and inscribed circle)"
      preemerging: "The README has no answers to the bolded or listed questions"
      beginning: "The README answers fewer than half of the questions, or the answers are one-word guesses; questions: the area of the unit square and the area of the inscribed circle"
      progressing: "The README answers most of the questions with correct reasoning, but one is missing or incomplete; questions: the area of the unit square and the area of the inscribed circle"
      proficient: "The README answers every question correctly in full sentences that show your reasoning; questions: the area of the unit square and the area of the inscribed circle"
    - weight: 8
      description: "Function estimatePi(int iterations) exists"
      preemerging: "The function is missing"
      beginning: "The function exists but has the wrong name, parameters or return type"
      progressing: "The function is right but prints instead of returning the result"
      proficient: "estimatePi takes an int iterations parameter and returns a double estimate"
    - weight: 10
      description: "Generate random (x, y) pairs between 0 and 1"
      preemerging: "No random points are generated"
      beginning: "Only x or only y is random, or the range is not 0 to 1"
      progressing: "Random pairs are generated, but one value is computed inconsistently (for example, a new value each time it is checked)"
      proficient: "Each iteration generates one x and one y with Math.random, both between 0 and 1, and keeps them for the check"
    - weight: 12
      description: "Count points inside the circle using x^2 + y^2 <= 1"
      preemerging: "No count of points inside is kept"
      beginning: "The counter exists but the circle test is wrong (for example, uses x + y)"
      progressing: "The test is right but the counter is reset in the loop or the boundary uses < instead of <="
      proficient: "A counter increases when x squared plus y squared is less than or equal to 1, and is declared outside the loop"
    - weight: 12
      description: "Compute the estimate of pi"
      preemerging: "No estimate is computed"
      beginning: "The estimate is only the ratio (about 0.785) or is always 3.0 from integer division"
      progressing: "The estimate uses floating point division but one detail is wrong (for example, divides by the wrong number)"
      proficient: "The estimate is four times the in-circle count divided by iterations using floating point division, and is near 3.14 for large iteration counts"
    - weight: 9
      description: "main runs 10 to 10,000,000 iterations in a loop"
      preemerging: "The function is called once"
      beginning: "The function is called several times by copy and paste"
      progressing: "A loop runs but does not reach 10,000,000 or does not multiply by 10 each time"
      proficient: "A for loop multiplies the iteration count by 10 from 10 to 10,000,000 and calls estimatePi each time"
    - weight: 9
      description: "Print iterations, estimate and error"
      preemerging: "Nothing is printed"
      beginning: "Only the estimate is printed"
      progressing: "The estimate and iterations are printed but the error from the actual value is missing or wrong"
      proficient: "Each trial prints the number of iterations, the estimate of pi, and the error from Math.PI"
    - weight: 9
      description: "README compares two runs of the program"
      preemerging: "The README says nothing about running twice"
      beginning: "The README says the values changed but gives no numbers"
      progressing: "The README compares two runs with numbers but does not say how large the changes are"
      proficient: "The README reports error values from two runs, says whether they changed, and by about how much for small and large iteration counts"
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
      beginning: "Several names break the Style Guide, or required names given on this page are not used; the function name estimatePi and the parameter name iterations are spelled exactly as given"
      progressing: "Names follow the Style Guide and the required names from this page, with one or two exceptions"
      proficient: "Every class, function and variable name follows the Style Guide (camelCase, descriptive), and every name this page requires is spelled exactly as given; the function name estimatePi and the parameter name iterations are spelled exactly as given"
    - weight: 5
      description: "Documentation"
      preemerging: "There is no README and no comments or Javadoc"
      beginning: "A README or comments are present but thin: the README does not say how to run the program, or comments only restate the code"
      progressing: "The README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "The README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
  readings:
    - rtitle: "Iteration Activity"
      rlink: "../Activities/Iteration/For"
      
tags:
  - iteration
  
---

In this lab, you will use iteration to help you avoid writing (and debugging, and fixing, and maintaining) the same code over and over again.  Specifically, we will estimate the value of <span>\\(\pi\\)</span> using iteratively generated random numbers.

Imagine a unit square with a circle inscribed.  The diameter of the circle is 1, since the length of a side of the unit square (in which the circle is inscribed) is 1.

**Question: what is the area of the square, and what is the area of the circle?**

See [this article](https://academo.org/demos/estimating-pi-monte-carlo/) for an animation showing the estimation of the value of <span>\\(\pi\\)</span> as the ratio of the number of points that fall inside of the area of the circle to the number of points that fall inside the area of the square.

## What to Do

Generate 10 pairs of random numbers (x and y coordinates) between 0 and 1.  Only some (or perhaps none!) of these points lie inside the circle, but all of these points lie inside the unit square.  The ratio of the points inside the circle to the points inside the square should approximate the ratio of the area of the circle to the area of the square, given enough points.

<span>\\(\frac{A_{circle}}{A_{square}} = \frac{\pi \times r^{2}}{s^{2}}\\)</span>

Since we're using a unit square with side length <span>\\(s = 1\\)</span>, we know that <span>\\(r = 0.5\\)</span>.  This gives us the following:

<span>\\(\frac{A_{circle}}{A_{square}} = \frac{\pi \times 0.5^{2}}{1^{2}}\\)</span><br>
<span>\\(\frac{A_{circle}}{A_{square}} = \pi \times 0.25\\)</span><br>

Amazingly, the ratio of data points inside the circle to those inside the square is <span>\\(\frac{\pi}{4}\\)</span>.  In fact, since every data point is inside the square (because x and y are both between 0 and 1), the percentage of data points inside the unit circle will approximate <span>\\(\frac{\pi}{4}\\)</span>.

We know that a point `(x, y)` lies within a unit circle if <span>\\(x^{2} + y^{2} \leq 1\\)</span>.  Thus, you can create a program with a function `estimatePi` that accepts a parameter that specifies the number of pairs of random numbers `(x, y)` to generate.  Return the percentage of those random pairs that lie within the unit circle.

Call this function for various numbers of iterations (for example, 10, 100, 1000, 10000, 100000, 1000000, and 10000000), and compute the error from the actual value of <span>\\(\frac{\pi}{4}\\)</span>.  Now, run it a second time: do the error values change?  If so, by how much?

Here is an example loop that you might include in your `estimatePi` function, to get you started.  I recommend accepting an `int` parameter in `estimatePi` called `iterations` that indicates how many times to run the loop each time, as follows:

```java
public static double estimatePi(int iterations) {
    int inCircle = 0;
    
    for(int i = 0; i < iterations; i++) {
        // TODO: Compute a random x value using Math.random()
        
        // TODO: Compute a random y value using Math.random()
        
        // TODO: Compute x-squared and y-squared
        
        // TODO: if x-squared added to y-squared is less than or equal to 1, increment a counter inCircle 
        // ... (in other words, set inCircle equal to inCircle plus 1)
        
    }
    
    // TODO: your estimate of pi is equal to four times the counter divided by iterations
    // ... but watch out for integer division!  Consider multiplying one of the integers by 1.0 
    // ... during the division to ensure that you use floating point values that do not round!
    // ... if you get 3.0 as your estimate of pi, you might be integer dividing here by mistake.
    
    // TODO: Return the estimate of pi
}

public static void main(String[] args) {
    double piEstimate = estimatePi(1000); // use 1000 iterations this time
    
    // TODO: Your error is Math.PI - piEstimate: print this error, your number of iterations, 
    // ... and your estimate of pi
    
    // TODO: Try putting this main code into a loop of its own, that starts with 10 iterations, and 
    // multiplies by 10 each time through the loop, until you have performed 10000000 iterations.  
    // This way, you will automatically run all your trials for you!
    // ... Try using a for loop that counts from i = 10 up to i = 1000000, with i*=10 to multiply i by 10
    // ... all your code inside main (the call to piEstimate, and your print statements) will go inside 
    // ... this for loop!
}
```

## What to Turn In

1. One exported NetBeans project ZIP, named `montecarlopi-<lastname>.zip` (This page does not set a name, so use the pattern `<assignment>-<lastname>`). Upload it once on the Canvas submission page for this lab.
2. Inside the ZIP: your `.java` source file or files (with `estimatePi`).
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
5. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Your submissions must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**
