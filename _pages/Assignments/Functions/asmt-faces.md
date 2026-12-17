---
layout: assignment
permalink: /Assignments/Faces
title: "CS173: Intro to Computer Science - Drawing Faces"


info:
  coursenum: CS173
  points: 100
  goals:
    - To write a function that accepts parameters and draws a figure on the screen according to those parameters
    - To explore the composition of colors in the RGB color system
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "One face drawn"
        one: "Nothing is drawn yet."
        two: "A face circle or some features appear, but not all of them."
        three: "A face circle with eyes, nose and smile appears in the window."
      - description: "drawHappyFace started"
        one: "No function yet."
        two: "drawHappyFace exists, but it takes no parameters or still uses fixed numbers."
        three: "drawHappyFace takes x, y and radius, and at least some features are computed from them."
      - description: "Questions for feedback"
        one: "No questions or notes."
        two: "A question or a blocker is described, but not what you tried."
        three: "Specific questions about what is hard, with what you already tried."
      - description: "Submitted on time"
        one: "Submitted after the first-draft due date."
        two: "Submitted within a day after the first-draft due date."
        three: "Submitted by the first-draft due date."
      - description: "Documentation, files and organization"
        one: "No README or comments, and the work is not in the form the directions ask for."
        two: "Some comments or a short README, or the files are present but disorganized."
        three: "A short README and comments explain what runs so far, the files are in the exported project, and the code is indented and spaced consistently."
      - description: "Naming"
        one: "Names do not follow the assignment or are mostly single letters."
        two: "Some required names are right and some variables are unclear."
        three: "The function is named drawHappyFace as the directions ask, and variables are meaningful."
  rubric:
    - weight: 8
      description: "Draws a circle for the face, centered in the window with coordinates between 0 and 1"
      preemerging: "No face circle appears, or the program does not compile or run"
      beginning: "A circle appears, but it is partly off the window or its coordinates are outside 0 to 1"
      progressing: "The circle is inside the window, with a position or size that does not match the parameters"
      proficient: "A face circle is drawn at the given x and y with the given radius, completely inside the window"
    - weight: 7
      description: "Draws circles for the eyes inside the face circle"
      preemerging: "No eyes are drawn"
      beginning: "One eye is drawn, or the eyes fall outside the face circle"
      progressing: "Both eyes are inside the face circle, but not placed symmetrically"
      proficient: "Two eye circles sit symmetrically inside the face circle, sized as a fraction of the face radius"
    - weight: 6
      description: "Draws an arc for the nose"
      preemerging: "No nose is drawn"
      beginning: "A nose is drawn as something other than an arc, or it falls outside the face"
      progressing: "An arc nose is inside the face, but its position or angles look wrong"
      proficient: "An arc nose is drawn inside the face at a sensible position, using the arc angles correctly"
    - weight: 6
      description: "Draws an arc for the smile"
      preemerging: "No smile is drawn"
      beginning: "A smile is drawn as something other than an arc, or it falls outside the face"
      progressing: "An arc smile is inside the face, but it opens the wrong way or is clipped"
      proficient: "An arc smile is drawn inside the face and curves upward like a smile"
    - weight: 12
      description: "Creates a function called drawHappyFace that computes the features from its x, y and radius parameters instead of hard coding them"
      preemerging: "There is no drawHappyFace function, or all of the face is drawn with fixed numbers"
      beginning: "drawHappyFace exists, but most feature positions and sizes are fixed numbers"
      progressing: "Every feature is computed from the parameters, with one or two fixed numbers left in"
      proficient: "Every eye, nose and smile position and size is computed from x, y and radius, so the whole face scales and moves with its parameters"
    - weight: 8
      description: "Calls drawHappyFace at least 3 times from main with different parameters, so the faces do not overlap and stay inside the window"
      preemerging: "drawHappyFace is called once or not at all"
      beginning: "It is called 3 times, but with the same parameters so the faces overlap"
      progressing: "Three or more faces with different parameters appear, but one overlaps another or leaves the window"
      proficient: "At least three faces with different positions and sizes appear in the window, none overlap, and every feature is inside its face circle"
    - weight: 10
      description: "Adds red, green and blue int parameters to drawHappyFace and sets the pen color with them"
      preemerging: "No color parameters exist and the face is drawn in the default color"
      beginning: "The function takes color parameters, but the color is not set or uses values outside 0 to 255"
      progressing: "The pen color is set from the parameters, but one call in main uses the same color as another or sets it after drawing"
      proficient: "Three int parameters build a Color that is set before drawing, and each call in main passes its own red, green and blue values from 0 to 255"
    - weight: 8
      description: "Answers the written questions about the x, y and radius of the left and right eyes"
      preemerging: "No answers to the questions are in the README"
      beginning: "One question is answered, or the answers are numbers with no explanation"
      progressing: "Both questions are answered, with an error in the second answer or in how the right eye is computed"
      proficient: "Both questions are answered correctly, with numbers for the first and formulas in terms of faceX, faceY and faceRadius for the second, and an explanation of how you got them"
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
      beginning: "A README is present but does not describe the program or how to run it, or comments exist for only a few functions; the README tells where the algs4.jar library must be added"
      progressing: "A README describes what you did and how to use the program, and most functions have javadoc style comments, with one gap"
      proficient: "A README describes what you did, how you did it, and how to use the program, and every function has a javadoc style comment that says what it does, its parameters, and what it returns; the README tells where the algs4.jar library must be added"
    - weight: 3
      description: "All required files included"
      preemerging: "Most of the items under What to Turn In are missing, or the submission does not open"
      beginning: "About half of the required items are present: the .java file with drawHappyFace and main, the README, and the exported project"
      progressing: "Every required item is present except one, or one required item is empty or will not open"
      proficient: "Every required item is present and opens: the .java file with drawHappyFace and main, the README, and the exported project"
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
      preemerging: "Names mostly do not follow the assignment or the Style Guide (single letters, no case convention)"
      beginning: "Some required names are wrong or missing (the drawHappyFace function and its x, y, radius, red, green and blue parameters), and variable names are often unclear"
      progressing: "Required names are exact, with a few variables or methods whose names are unclear or use inconsistent case"
      proficient: "Every required name is exact (the drawHappyFace function and its x, y, radius, red, green and blue parameters), and variables and methods have meaningful names in consistent camelCase, with the ZIP and README named as the directions ask"
    - weight: 10
      description: "Use of first-draft feedback"
      preemerging: "No sign that the first-draft feedback was read, and the revision does not mention it."
      beginning: "The feedback is mentioned, but the revision changes little."
      progressing: "The revision changes things in response to the feedback, and a short note says what changed and why."
      proficient: "The revision responds to the feedback throughout, and a short reflection says what changed, what did not, and why."
  readings:
    - rtitle: "Functions Activity"
      rlink: "../Activities/Functions"
  questions:
    - "What is an x, y, and radius value that you might use to draw the left eye on a face whose <code>x = 0.2</code>, <code>y = 0.3</code>, and <code>radius = 0.2</code>?  How about the right eye?"
    - "What is an x, y, and radius value that you might use to draw the left eye on a face whose <code>x = faceX</code>, <code>y = faceY</code>, and <code>radius = faceRadius</code>?  How about the right eye?  In other words, how did you compute the x, y, and radius values for the eyes, given the values for the face?"
      
tags:
  - graphics
  - functions
  
---

## Getting Started with the StdDraw Library

### Adding the Princeton stdlib Library to Your Project
The `edu.princeton.cs.algs4.StdDraw` class contains a library that will draw polygons and other shapes on a window.  The coordinates of this window are assumed to range from [0, 1].  This class is contained in the [algs4.jar](https://algs4.cs.princeton.edu/code/algs4.jar) file provided by Robert Sedgewick.

First, download the jar to a location you'll remember.  To use this jar, after creating a Java project in NetBeans as usual, right-click on the project in your left project navigation pane (you can click the `Window` menu and select `Projects` if you don't see this), and click `Properties`, as shown:

![]({{ site.baseurl }}/images/netbeans/ProjectProperties.png)

Click the `Libraries` category on the left side of the window that appears.  Then click, the `+` sign next to the word `Classpath`, and click `Add JAR/Folder`, as shown:

![]({{ site.baseurl }}/images/netbeans/LibrariesAnt.png)

Finally, navigate to the jar file you downloaded earlier, and double click on it to add it to your project.  Click OK to close the window, and you're done!

In your program, you can add the following `import` line at the top:

```java
import edu.princeton.cs.algs4.*;
```

### Background Information: Basic Drawing Functionality
You can draw arcs and circles using the following methods, once you add the jar to your project, by calling one of these functions from your program.  This is just for your reference - do not include this code in your project, as it is already present in the jar file you imported!

```java
// DO NOT COPY THIS PART OF THE CODE - THIS IS JUST A REFERENCE!
// These are like Math.pow() - functions that the jar file provides
// now you have functions called StdDraw.circle and StdDraw.arc, that 
// look like the below functions.

// Assumption: the edu.princeton.cs.algs4 package is imported in this file with
// import edu.princeton.cs.algs4.*;

//... then inside your class, and inside main(), you can call these functions:

// x and y are the center coordinates of the circle
// radius is the radius of the circle (or the circle traced by the arc)
// angle1 and angle2 are the angles traced by the arc from the starting and ending points, respectively
//      ... where 0 is the 3 o'clock position, and 90 is 12 o'clock, 180 is 9 o'clock, and 270 is 6 o'clock.  
//      ... angle1 is where to start tracing the circle, and angle2 is where to stop.
public static void arc(double x, double y, double radius, double angle1, double angle2)
public static void circle(double x, double y, double radius)
```

For example, you can draw a circle centered at the middle of the window, with a radius of 0.5 (since the window has dimensions 1 by 1, this circle will take up the whole window):

```java
StdDraw.circle(0.5, 0.5, 0.5); // put this inside your public static void main() function.
StdDraw.arc(0.5, 0.5, 0.4, 90, 270); // this draws a circle inside, but only a semi-circle
```

Here is a [list of all the functions provided by StdDraw](https://introcs.cs.princeton.edu/java/stdlib/javadoc/StdDraw.html#method.summary), in addition to the `circle` and `arc` functions given above.

## Part 1: Drawing Faces
Using the `StdDraw` methods and examples above, try drawing a "happy face" at the center of the window.  Recall that the coordinate plane of the window on the x and y axes ranges from 0 to 1, so your coordinates should always be in this range.  Your happy face should have:

- a circle for a face
- circles for eyes inside the face circle
- an arc for the nose 
- an arc for the smile  

For fun, you can add some eyebrows with arcs, too!

### Creating a Function to Encapsulate Your Face Drawing Functionality
Now, create a function called `drawHappyFace` that draws a face centered at coordinates given as function parameters.

Instead of hard-coding the `x`, `y`, and `radius` values for your face, calculate them based on the input parameters.  For example, your eyes might have a `y` value that is equal to the given `y` parameter plus or minus one-half the `radius` (this is just an example - feel free to play with the values like this and see where the eyes end up for yourself!).  I suggest hard-coding values at first to see the relationship between `x`, `y`, and `radius`, and the ultimate placement of the facial features.

As an example, suppose you wish to draw a "left eye" that is halfway between the left edge of the face circle, and the center of the circle.  The x-coordinate of the center of the eye would be equal to the center of the face circle minus half the radius of the face circle.  The radius of the eye might be, for example, some fraction of the radius of the face circle (perhaps 10%).  You can compute variables for the x, y, and radius of the circles and arcs based upon the x, y, and radius of the face circle itself.  This is a trial-and-error process, and there is no specific correct answer: play with the values and see where the elements are drawn.  Sketching this on paper and labeling the x and y points is a helpful idea.

### Calling the Function Multiple Times to Draw Several Figures  
From your `main` function, call your `drawHappyFace` function at least 3 times, with different parameters, to draw at least 3 faces on different parts of the screen.  The faces should not overlap on the screen, and the elements within each face should appear inside the face circle.  Make sure the faces appear inside the window, and the features of the face appear inside the circle of the face!

## Part 2: Changing the Color

### Background: Color Coding
To create the color codings, the proportion of votes cast for each of (up to) three candidates is converted into a RGB color.  An RGB color is defined by a "tuple," or collection of values: each value in this 3-tuple represents the proportion of red, blue, and green to be mixed in to the color shown.  This is called a 3-tuple because there are three values in the tuple (the red, blue, and green proportion).

We will use 24-bit color in this example, meaning that each of the three values (red, green, and blue) in the tuple can be represented with an 8-bit value.  

<details>
  <summary>How many different values can you represent with an 8-bit value?  In other words, how many different pure "red" colors are there?  There will be an equal number of pure "blue" and pure "green" values as well.  (Click to reveal)</summary>
  
  Since each of the 8 bits is a binary bit value (0 or 1), there are two possibilities for each of the eight bit fields.  Thus, there are <span>\(2^{8}\)</span> different values that can be represented using an 8-bit entry, or 256 distinct shades of pure red, pure blue, or pure green.  This includes the colors black (a value of 0) and white (a value of 255).
  
</details>

<details>
  <summary>How many different values can you represent with a 24-bit value?  In other words, how many different colors can we work with in total?  (Click to reveal)</summary>
  
  There are <span>\(2^{24}\)</span> or approximately 16 million colors that we can represent as combinations of the 256 possible red values, 256 possible blue values, and 256 possible green values.  This is the same as combining three entries of up to 256 possibilities each (the 256 reds, 256 greens, and 256 blues), or <span>\(256^{3}\)</span>.  By the law of exponents, <span>\(2^{24} = (2^{8})^{3} = 256^{3}\)</span>.
  
</details> 

The color wheel below from Wikipedia shows some example color mixtures.  These values are in hexadecimal, so they range from 0x00 to 0xff for decimal values 0 to 255.  Here is a [guide](https://www.khanacademy.org/math/algebra-home/alg-intro-to-algebra/algebra-alternate-number-bases/v/number-systems-introduction) from Khan Academy to number systems and converting between hexadecimal, binary, and decimal. 

![RGB Color Wheel from Wikipedia](https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/Palette_of_125_main_colors_with_RGB_components_divisible_by_64.gif

### Setting the Color
You can set the color of your face using integers for red, green, and blue, as follows:

```java
// Don't forget to add the import if you get an error here!  You can click on the light bulb in NetBeans and select the Import option
Color color = new Color(red, green, blue);
StdDraw.setPenColor(color); 
```

Modify your `drawHappyFace` function to accept three additional `int` parameters for red, green, and blue, and set the color in the beginning of your function so that the face draws in the color you specify (each color is a mixture of red, green, and blue, with values ranging from 0 to 255).  Modify your `main` function to provide red, green, and blue values of your choosing to each of your calls to `drawHappyFace`: use different colors each time!

You can visit [this page](https://www.rapidtables.com/web/color/RGB_Color.html) to identify red, green, and blue values for your favorite colors.  

## Extra Credit (10%): Drawing a Face Anywhere by Clicking the Mouse
You can click the mouse in the StdDraw window and obtain the x and y position of the mouse as variables.  This would allow you to pass those values to your `drawHappyFace` function and draw a face whenever you want, wherever you want!  This involves a technique called "iteration" which causes your code to run over and over to check for whether the mouse has been clicked.

```java
    public static void main(String[] args) {
        StdDraw.clear(); // clear the screen
        StdDraw.enableDoubleBuffering();

        while (true) {
            if (StdDraw.isMousePressed()) {
                // get mouse location
                double x = StdDraw.mouseX();
                double y = StdDraw.mouseY();
            
                // TODO: call your drawHappyFace function here using the x and y coordinates above!
                // You can choose your own radius and colors
                
                StdDraw.show();
            }
        }
    }
```

### Extra Credit (Additional 10%): Animations
The StdDraw library supports animations!  This also uses "iteration" which, over and over again, draws on the screen, clears the screen, and then re-draws the screen slightly differently.  Using [this article](https://introcs.cs.princeton.edu/java/stdlib/javadoc/StdDraw.html), search for the code segment that discusses animating graphics "moving in a circle" and try it out in your function!  Inside the loop, you'll call `StdDraw.clear()`, perform all of your drawing instructions, then call `StdDraw.show()` followed by `StdDraw.pause(20)` (or some small number of milliseconds).

## What to Turn In

1. One exported NetBeans project ZIP, named `faces-<lastname>.zip` (This page does not set a name, so use the pattern `<assignment>-<lastname>`). Upload it once on the Canvas submission page for this assignment.
2. Inside the ZIP: the `.java` file with `drawHappyFace` and `main`.
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. The `algs4.jar` library is NOT included in the ZIP. Your README says where `algs4.jar` must be added to the project.
5. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**
