---
layout: assignment
permalink: /Assignments/ASCIIArt
title: "CS173: Intro to Computer Science - ASCII Art"


info:
  coursenum: CS173
  points: 100
  goals:
    - To traverse and manipulate a 2-dimensional array
    - To compute weights from data features
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Per-pixel character mapping runs"
        one: "No output yet."
        two: "Characters print, but not from the nearest greyscale value."
        three: "Each pixel prints the character with the nearest greyscale value."
      - description: "Block averaging started"
        one: "No block code yet."
        two: "A block loop exists but it averages the wrong pixels or runs out of bounds."
        three: "A block loop averages non-overlapping blocks with width and height as parameters, even if the edges are not done."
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
        one: "Names ignore what the assignment specifies or are mostly single letters."
        two: "Some required names are right, but other names are unclear or inconsistent."
        three: "Required names (the ASCIIArt.java file and any methods written so far) are right, and other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 10
      description: "Computes each pixel individually: finds the index of the greyscale value nearest to the pixel and retrieves the matching character"
      preemerging: "Pixels are not converted to characters, or the program does not compile or run"
      beginning: "Characters print, but they do not come from the nearest value in GRAYSCALE_VALUES (for example the array index is used directly)"
      progressing: "The nearest character is chosen for most pixels, with a wrong result on a few pixels such as pure black or pure white"
      proficient: "Every pixel maps to the character whose GRAYSCALE_VALUES entry is nearest, checked on dark, middle and light pixels"
    - weight: 9
      description: "Finds the closest value in an array by tracking the smallest difference seen so far"
      preemerging: "No search of the array is present, or the loop does not finish"
      beginning: "A search runs, but it tracks the smallest value instead of the smallest difference, or it starts from a bad initial key"
      progressing: "The smallest difference is tracked correctly, with a minor error such as ties or the last array element"
      proficient: "The smallest difference is tracked from a large initial key, updated in the loop, and returns the right index for every grayscale value from 0 to 1"
    - weight: 8
      description: "Prints each row of text and a line break at the end of each row of blocks"
      preemerging: "Nothing prints, or all characters print on a single line"
      beginning: "Rows print, but line breaks are missing or in the wrong place so the picture is skewed"
      progressing: "The picture prints in rows, with a stray extra line or a missing final break"
      proficient: "One character per block prints across each row, with a line break after each row of blocks and none inside a row"
    - weight: 8
      description: "Block width and height are variables and function parameters, not hard coded"
      preemerging: "Block size is fixed at one pixel and cannot be changed"
      beginning: "The block size is a constant in the code, so changing it means editing several lines"
      progressing: "Width and height are parameters, but one loop or helper still uses a hard coded number"
      proficient: "Width and height are parameters used by every loop and helper, and 4 by 2, 8 by 4, and 2 by 1 blocks each produce a correct picture"
    - weight: 10
      description: "Averages the greyscale values of every non-overlapping rectangular block, then picks the closest character"
      preemerging: "No averaging is done, or the average is computed over the whole image"
      beginning: "Averages are computed, but blocks overlap, skip pixels, or the block is not twice as tall as it is wide in the sample calls"
      progressing: "Blocks are averaged correctly on the sample images, with one small error such as a wrong divisor"
      proficient: "Each non-overlapping block is averaged with the right divisor, and the closest character is printed for it, matching the example renderings"
    - weight: 8
      description: "Does not run out of bounds at the right and bottom edges, where blocks are smaller"
      preemerging: "The program crashes with an out of bounds error on the sample images"
      beginning: "It runs on some images but crashes when the image size is not a multiple of the block size"
      progressing: "Edge blocks work, but they are averaged with the wrong divisor"
      proficient: "Edge blocks are cut to the pixels that exist and averaged by their real count, with no crash on any image or block size"
    - weight: 6
      description: "Uses helper methods, such as one for the average of a block and one for the closest character"
      preemerging: "All code is in one method with no helpers"
      beginning: "One helper exists but it repeats work done in main or the loop"
      progressing: "Both helpers exist, with one that mixes two jobs or prints from inside"
      proficient: "A block average method and a closest character method each do one job, are called from the block loop, and return their result without printing"
    - weight: 6
      description: "Answers the written questions in the README (the character closest to 0.1 and the block positions question)"
      preemerging: "No answers to the questions are in the README"
      beginning: "One question is answered, or both are answered without showing how you got there"
      progressing: "Both are answered with a correct result, and the reasoning for one is thin"
      proficient: "Both are answered correctly and show how you got the answer, including the x location of the next and last block in the row"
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
      beginning: "A README is present but does not describe the program or how to run it, or comments exist for only a few functions; the README says how to run the program and which block size it uses"
      progressing: "A README describes what you did and how to use the program, and most functions have javadoc style comments, with one gap"
      proficient: "A README describes what you did, how you did it, and how to use the program, and every function has a javadoc style comment that says what it does, its parameters, and what it returns; the README says how to run the program and which block size it uses"
    - weight: 3
      description: "All required files included"
      preemerging: "Most of the items under What to Turn In are missing, or the submission does not open"
      beginning: "About half of the required items are present: ASCIIArt.java, the README, and the exported project"
      progressing: "Every required item is present except one, or one required item is empty or will not open"
      proficient: "Every required item is present and opens: ASCIIArt.java, the README, and the exported project"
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
      beginning: "Some required names are wrong or missing (the ASCIIArt.java file and the block average and closest character methods), or the other names follow no consistent convention"
      progressing: "Required names are exact, and other names are clear and mostly consistent, with a few unclear or inconsistent ones"
      proficient: "Every required name is exact (the ASCIIArt.java file and the block average and closest character methods), and all other names are meaningful and follow one reasonable convention of your choosing, applied consistently, including the names of the files you submit"
    - weight: 10
      description: "Use of first-draft feedback"
      preemerging: "No sign that the first-draft feedback was read, and the revision does not mention it."
      beginning: "The feedback is mentioned, but the revision changes little."
      progressing: "The revision changes things in response to the feedback, and a short note says what changed and why."
      proficient: "The revision responds to the feedback throughout, and a short reflection says what changed, what did not, and why."
  readings:
    - rtitle: "Arrays Activity"
      rlink: "../Activities/Arrays"
    - rtitle: "Iteration Activity"
      rlink: "../Activities/Iteration/For"
    - rtitle: "Conditionals Activity"
      rlink: "../Activities/Conditionals"  
  questions:
    - "What character is closest to pixel value 0.1?  How did you figure that out?"
    - "Suppose there are 20 pixels per row for an image that you're reading, your block size is 8 pixels wide, and you are reading the top row.  The upper left corner is pixel (0, 0).  What is the x pixel location for the next block that you read, and for the last block that you'll read in that row?"  
      
tags:
  - math
  - arrays
  - 2darrays
  
---

In this assignment \[[^1]\], you will work with with 2D arrays in Java with a concrete, visual application. Students will write a program to automatically generate ["ASCII Art"](https://en.wikipedia.org/wiki/ASCII_art), which is text that approximates a given image. An example is given below with the UC logo. In this assignment, we will restrict ourselves to characters in the ASCII subset of UTF-8, including lowercase letters, uppercase letters, and some special characters; hence the name "ASCII Art."

Please [download](../files/asmt-asciiart/ASCIIArt_master.zip) the skeleton code for this assignment. You will be editing `src/ASCIIArt.java`.

## Part 1: Grayscale Images and Text

As we discussed in our 2D arrays module, a 2D array is a natural data structure for image data, since an image is a two dimensional object with both an x and y coordinate for each pixel. In this assignment, we will be dealing with grayscale images, in which each pixel goes from black (0) to white (1). We usually treat the outer array index as a row (y coordinate) and the inner array index as a column (x coordinate). For instance, let's run the following code, using the methods provided in the assignment:

```java
Picture picture = new Picture("Examples/ursinus.png");
double[][] image = getGrayscaleArray(picture);
```

This code will load in the Ursinus image at the top of this page as a grayscale image. The figure below shows an example of how to index three different pixels in this image, as well as their value in the array. As you can see, pixels which are darker have a value closer to 0, and pixels which are lighter have a value closer to 1.

![Three Ursinus Bears in greyscale with sample pixels identified](../images/asmt-asciiart/Pixels.png)

To turn this into text, we observe that certain characters are "darker" than others if we squint our eyes; that is, certain characters require more ink than others to draw in the same area. Our goal, therefore, will be to print out darker characters for darker images in the region, and lighter characters for lighter regions. Let's consider using all of the character below, for example:

```
@#BW8gMN6&9RQqE0d$DbpmOa5AH2GZeKPS3X4U%kwohFVyzIsCu{xfn}tJTi17c=jYL?l[]v<>+|)r(/\*_!;^~":,-'.`
```

This can be represented as a constant string `GRAYSCALE_CHARS`, and can be found in the sample code provided. If you look closely, you will see that these characters have been sorted roughly in order from darkest to lightest. Assuming you're using the default font in Netbeans's console, the image below shows these characters blown up, along with the percentage of the canvas taken up by their ink:

![Grayscale characters with their relative ink weights, in descending order by their weight](../images/asmt-asciiart/sorted.png)

A constant array called `GRAYSCALE_VALUES` has also been provided, which is parallel to the array `GRAYSCALE_CHARS`, and which holds a 0 for the darkest one and a 1 for the lightest one. For instance:

```java
System.out.print(GRAYSCALE_CHARS.charAt(2) + " ");
System.out.print(GRAYSCALE_VALUES[2]);
```

prints out `B 0.08205`. This indicates that a `B` is a darker character, with a grayscale value of only about `0.08`.

### Finding the Smallest Item in an Array
To find any particular item in an array, you can iterate over the array and use a conditional to check its value.

![Searching an array](../files/manim/output/ArraySearch.gif)

Searching for the smallest item in an array is similar to searching an array, except that you don't have a specific key that you're looking for.  Instead, keep track of the smallest key value you've seen in the array so far, and update it if the current array item is smaller.  Choose an initial value for `key` that is so large that even the first item will seem smaller.

![Searching an array](../files/manim/output/ArraySearchLowest.gif)

## Part 2: Rectangular Averaging
At this point, we could simply print out a row of text for each row in the grayscale image, and print out the character at the index of `GRAYSCALE_VALUES` with the closest grayscale value. However, not only would this print out way too many characters, but the characters are only printed out half as wide as they are tall, so this would end up printing out an image that's stretched out by a factor of 2 vertically (the "aspect ratio" would be wrong). To address both of these problems, we can output a single character per block of pixels. In particular, we can average all of the grayscale values in a rectangular block that's twice as tall as it is wide, and print out a single character for this block. To see an example, let's consider taking a block that's 8 pixels tall and 4 pixels wide in different parts of an image of an Ursinus flag.

If we take a block in a bright region, the average grayscale is very high, so it ends up getting a single quote, which has very little ink.

![Ursinus flag with a bright pixel in the upper right region highlighted](../images/asmt-asciiart/Flag_24_48.png)

If we take a dark region in the tree, the average is quite low, and it gets an uppercase B, which is one of the characters that uses the most ink.

![Ursinus flag with a dark pixel in the upper right region highlighted](../images/asmt-asciiart/Flag_48_24.png)

If we take a block that's one one of the bricks, it's somewhere in between, so the average is about middle gray, which ends up getting a lowercase c, which uses a medium amount of ink.

![Ursinus flag with a medium-dark pixel in the upper right region highlighted](../images/asmt-asciiart/Flag_280_32.png)

When you do this, you should take all non-overlapping blocks in the image that you can. So, for instance, the above image is `466x466` pixels. This means that if we use a block that's 8 tall and 4 wide, we can fit 59 blocks from top to bottom and 117 blocks from left to right. For instance, the block that started at row 28 and column 32 in the above image is 35 rows down and 8 columns over.

**Be careful not to run out of bounds when taking pixels in a block.** The rightmost and bottommost blocks won't actually have 8x4 pixels in them, because you'll run out of space.  Below is an example on traversing subpixels in a 2-dimensional array (the graphic!).

![Manim animation of traversing subsquares in a 2D array](../files/manim/output/SubMatrixExample1.gif)

## Code to Write
You should fill in `ASCIIArt.java` to print out rows of text to create ASCII art following the above procedure. You will have to come up with your own methods and way of organizing the code, but you should do the following steps at some point:

- Begin by computing each pixel individually (that is, a width and height of 1).  Find the index of the greyscale value nearest to your pixel, and retrieve the corresponding index from the greyscale characters array.  This is the character that most closely resembles your pixel.
- Print that pixel to the screen as you move across the row of pixels.  Print line breaks at the end of each row of blocks.
- Now, modify this program to specify a width and height of a block.  For example, if your width is 4 and your height is 8, you will iterate over the first 8 rows, and the first 4 columns, computing the average greyscale value in the image.  You would then consider the first 8 rows and the next set of 4 columns, and so on.  When you reach the end of the row, repeat this process for the next set of 8 rows.  Your function and loop should not hard code the width and height: they should be variables and function parameters!
- For each non-overlapping block, average the greyscale values in that block, find the character with the closest grayscale value according to `GRAYSCALE_VALUES`, and print that character out, like you did before.

## Hints
- In the Horstmann book, example 6.3.2 is a helpful reference for finding averages, and example 6.3.3 is a helpful example for finding the closest value to another value when you're converting from brightness to a character.  This is similar to finding the minimum value in a list - except that you are now finding the minimum difference from your greyscale value (how can you compute this?).
- You'll have to come up with your own way of organizing the code, but it may be a good idea to make a separate method to compute the average grayscale value in a block, and to call this method within a loop that loops through all blocks. You may also want to make a method that finds the character that's closest to a particular grayscale value.
- As usual, a part of your grade will be on style. So, among other things, be sure you're naming your variables and methods appropriately.
- Be careful not to go out of bounds when extracting blocks. Blocks at the edges may be smaller than other blocks since you'll run out of space.
- When you look at the text printed to the console, you will probably have to make the font size very small to see the full picture. `CTRL DOWN` makes the console text smaller and `CTRL UP` makes the text larger

## Examples
Below are some examples of ASCII art generated with a working implementation.

### Ursinus Bear Logo
The following image has been provided in the starter code `Examples/` directory.

![Ursinus Bear Logo](../images/asmt-asciiart/ursinus.png)

You can load this in with the following code

```java
Picture picture = new Picture("Examples/ursinus.png");
double[][] image = getGrayscaleArray(picture);
```

Using blocks with 4 rows tall and 2 columns wide, we get the following ASCII art image:

![Ursinus Bear Logo ASCII Rendering](../images/asmt-asciiart/ursinus_4_2_text.png)

### Parker's Pumpkin
The following image has been provided in the starter code `Examples/` directory. It was created by Parker Fairchild in CS 476.

![Parker's Pumpkin](../images/asmt-asciiart/pumpkin.png)

You can load this in with the following code

```java
Picture picture = new Picture("Examples/pumpkin.png");
double[][] image = getGrayscaleArray(picture);
```

Using blocks with 4 rows tall and 2 columns wide, we get the following ASCII art image:

![Parker's Pumpkin ASCII Rendering](../images/asmt-asciiart/pumpkin_4_2_text.png)

### Mona Lisa
The following image has been provided in the starter code `Examples/` directory. 

![Mona Lisa](../images/asmt-asciiart/MonaLisa.png)

You can load this in with the following code

```java
Picture picture = new Picture("Examples/MonaLisa.png");
double[][] image = getGrayscaleArray(picture);
```

Using blocks with 4 rows tall and 2 columns wide, we get the following ASCII art image:

![Mona Lisa ASCII Rendering](../images/asmt-asciiart/MonaLisa_4_2_text.png)

### R2 D2
The following image has been provided in the starter code `Examples/` directory. 

![R2 D2](../images/asmt-asciiart/r2d2.png)

You can load this in with the following code

```java
Picture picture = new Picture("Examples/r2d2.png");
double[][] image = getGrayscaleArray(picture);
```

Using blocks with 8 rows tall and 4 columns wide, we get the following ASCII art image:

![R2 D2 ASCII Rendering](../images/asmt-asciiart/r2d2_8_4_text.png)

### Ursinus Flag
The following image has been provided in the starter code `Examples/` directory. 

![Ursinus Flag](../images/asmt-asciiart/ursinusFlag.png)

You can load this in with the following code

```java
Picture picture = new Picture("Examples/ursinusFlag.png");
double[][] image = getGrayscaleArray(picture);
```

Using blocks with 2 rows tall and 1 column wide, we get the following ASCII art image:

![Ursinus Flag ASCII Rendering](../images/asmt-asciiart/ursinusFlag_2_1_text.png)

## Extra Credit: Art Contest
As an optional part of this assignment, students may create a submission as part of an art contest. Any submission whatsoever will receive 7.5% extra credit points, and the winner will receive an additional 7.5% extra cedit points.

In your README, in addition to the standard questions, please also indicate if you have a submission for the art contest. If so, do you give your permission to post publicly on the class web site? What name/pseudonym should I use when posting?

## What to Turn In

1. One exported NetBeans project ZIP (this page does not set a name, so name it clearly and use the same convention for every file you submit). Upload it once on the Canvas submission page for this assignment.
2. Inside the ZIP: `src/ASCIIArt.java` with your block average and closest character methods, and the rest of the skeleton project as you received it.
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**

[^1]: Developed by [Prof. Chris Tralie](https://www.ctralie.com/)  
