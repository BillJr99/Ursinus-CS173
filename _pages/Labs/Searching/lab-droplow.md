---
layout: assignment
permalink: /Labs/DropLowest
title: "CS173: Intro to Computer Science - Searching: Dropping the Lowest Score"


info:
  coursenum: CS173
  points: 100
  goals:
    - To search an array using iterative approaches
  rubric:
    - weight: 8
      description: "Step 0: generateRandomArray(N) returns an ArrayList<Double> of N random values"
      preemerging: "The function is missing or does not compile"
      beginning: "The function exists but returns the wrong type or the wrong number of values"
      progressing: "The function returns an ArrayList<Double> of random values, but the size is off or the values are not random"
      proficient: "generateRandomArray takes an int N, loops N times adding a random Double, and returns an ArrayList<Double> of exactly N values"
    - weight: 13
      description: "Step 1: linear search for the smallest item"
      preemerging: "No search is written, or the smallest item is not found"
      beginning: "The search finds a value but not always the smallest, or returns the value instead of the index"
      progressing: "The search returns the right index for most arrays but fails in one case (for example, the smallest value is first, as in 0, 8, 4, 2, 6, 5)"
      proficient: "A linear search tracks the smallest value seen so far and its index, starts from the first element or a very large value, and returns the correct index for any array, with a single return at the end"
    - weight: 7
      description: "The smallest item is removed and printed"
      preemerging: "The array is not changed and nothing is printed"
      beginning: "The smallest item is printed but not removed, or the wrong item is removed"
      progressing: "The right item is removed, but the array or the removed item is not printed"
      proficient: "The smallest item is removed using its index, and the removed item and the updated ArrayList are printed"
    - weight: 6
      description: "Step 2: count of loop iterations"
      preemerging: "No loop iterations are counted"
      beginning: "A counter exists but is not incremented inside the loop or is never printed"
      progressing: "The counter is printed, but it is off by one or is reset inside the loop"
      proficient: "An int counter is incremented once per loop iteration of the search and printed after the loop"
    - weight: 6
      description: "Search and count are in one function called from main"
      preemerging: "All the code is in main"
      beginning: "The search is in a function but main contains duplicated search code"
      progressing: "The function exists and is called, but main also does part of the work"
      proficient: "The search, removal and counting are in one function that main calls, and main does not repeat the search"
    - weight: 6
      description: "Step 3: main calls the function with several array sizes"
      preemerging: "The function is called once with one array size"
      beginning: "The function is called two or three times by copy and paste"
      progressing: "The function is called in a loop but with sizes that do not show a trend (for example, all similar)"
      proficient: "main uses a loop to call the function with several increasing array sizes and prints the size and iteration count for each"
    - weight: 8
      description: "Step 3: plot of iterations against array size"
      preemerging: "No plot is provided"
      beginning: "A plot is provided but the axes are swapped, unlabeled or missing the data"
      progressing: "A line graph of iterations (y) against array size (x) is provided with a missing label or title"
      proficient: "A line graph in the submission shows array size on the x-axis and iteration count on the y-axis, with labeled axes and the data from your runs"
    - weight: 8
      description: "Step 4: unit tests"
      preemerging: "There are no unit tests"
      beginning: "Trivial tests are present (for example, one array)"
      progressing: "Tests cover typical arrays but not boundary cases (smallest first, smallest last, one element, duplicates)"
      proficient: "JUnit tests cover the search and removal for typical arrays and boundary cases (smallest first, smallest last, duplicates, one element), and all pass"
    - weight: 13
      description: "README answers to the written questions"
      preemerging: "The README has no answers to the bolded or listed questions"
      beginning: "The README answers fewer than half of the questions, or the answers are one-word guesses; questions: smallest value and index for 7, 8, 4, 2, 6, 5 and for 0, 8, 4, 2, 6, 5 with the comparisons and tracked values, why the return is at the end, the first index and value of the ArrayList, and what you notice about the shape and direction of the plot"
      progressing: "The README answers most of the questions with correct reasoning, but one is missing or incomplete; questions: smallest value and index for 7, 8, 4, 2, 6, 5 and for 0, 8, 4, 2, 6, 5 with the comparisons and tracked values, why the return is at the end, the first index and value of the ArrayList, and what you notice about the shape and direction of the plot"
      proficient: "The README answers every question correctly in full sentences that show your reasoning; questions: smallest value and index for 7, 8, 4, 2, 6, 5 and for 0, 8, 4, 2, 6, 5 with the comparisons and tracked values, why the return is at the end, the first index and value of the ArrayList, and what you notice about the shape and direction of the plot"
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted 6 or more days after the due date (after the 10 day window closed), or never submitted"
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)"
      progressing: "Submitted 1 to 2 days after the due date (10 to 20 percent late penalty)"
      proficient: "Submitted on or before the due date and time"
    - weight: 3
      description: "Submission logistics"
      preemerging: "You submitted in the wrong place or format (for example, a project folder, a screenshot, or a link instead of an exported ZIP), or your submission cannot be opened"
      beginning: "You submitted in the right place but not the exported project ZIP, or you made more than one conflicting submission"
      progressing: "You submitted the exported project ZIP once in the right place, with one minor issue (for example, you exported before saving the README, or the ZIP has a different name than the project)"
      proficient: "You submitted one exported project ZIP in the right place, it opens without errors, and it contains your saved README"
    - weight: 4
      description: "All required files included"
      preemerging: "You left out two or more required files (for example, both the README and the source file)"
      beginning: "You left out one required file, or a file is empty or does not open; expected: the exported project ZIP, the .java source and test files, the plot (for example, the Excel file or an image of the graph) and the saved README"
      progressing: "You included every required file and each one opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the .java source and test files, the plot (for example, the Excel file or an image of the graph) and the saved README"
      proficient: "You included every required file, complete and opening; expected: the exported project ZIP, the .java source and test files, the plot (for example, the Excel file or an image of the graph) and the saved README"
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "Your ZIP is mostly extra material (build output, compiled files, or several old copies of the project)"
      beginning: "Your ZIP contains a large amount of extra material (for example, a build or dist folder, or several copies of the project)"
      progressing: "Your ZIP contains one or two stray items (for example, a compiled .class file, an IDE settings folder, or an OS file such as .DS_Store)"
      proficient: "Your ZIP contains only the project source, the assignment files and the README, with no build output, compiled files, IDE or OS junk, or duplicate copies"
    - weight: 3
      description: "Organization and formatting"
      preemerging: "Your code is not indented or spaced consistently, and the project layout is hard to follow"
      beginning: "Your indentation or spacing is inconsistent in several places, or your code is not in a logical order"
      progressing: "Your indentation and spacing are consistent with a few isolated slips, and your project layout is logical"
      proficient: "Your indentation and spacing are consistent throughout, your blocks are in a logical order, and your project layout is clear"
    - weight: 3
      description: "Naming"
      preemerging: "Your names mostly ignore what the assignment specifies, and the rest are single letters or give no clue to their purpose"
      beginning: "Some of your required names are wrong or missing (the function name generateRandomArray), or the other names follow no consistent convention"
      progressing: "Your required names are exact, and your other names are descriptive and mostly consistent, with a few unclear ones"
      proficient: "Every one of your required names is exact (the function name generateRandomArray), and every other name is meaningful and follows one convention you chose, applied consistently, including your file names"
    - weight: 5
      description: "Documentation"
      preemerging: "You included no README and no comments or Javadoc"
      beginning: "Your README or comments are thin: the README does not say how to run the program, or your comments only restate the code"
      progressing: "Your README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "Your README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
  readings:
    - rtitle: "ArrayList Activity"
      rlink: "../Activities/ArrayList"  
    - rtitle: "Iteration Activity"
      rlink: "../Activities/Iteration/For"
  questions:
    - "Given an array containing the following values: <code>7, 8, 4, 2, 6, 5</code>, which index contains the smallest value?  What questions or comparisons did you have to ask to locate it?  What values did you have to keep track of?"
    - "Given an array containing the following values: <code>0, 8, 4, 2, 6, 5</code>, which index contains the smallest value?  What questions or comparisons did you have to ask to locate it?  What values did you have to keep track of?"
      
tags:
  - searching
  
---

In this lab, you will write and test functions to drop the lowest score in an `ArrayList<Double>` of test scores, and then return the average of the remaining items.

### Step 0: Creating an Array of Random Values
Since you'll be searching arrays for small items, it would be useful to have a function to generate an array of random values.  Write a function `generateRandomArray` that accepts an `int N` representing the desired size of the array.  You can create an `ArrayList` of `Double` values like this:

```java
ArrayList<Double> arr = new ArrayList<Double>(); // note the use of a capital D in the word Double
```

[Review](https://docs.oracle.com/javase/8/docs/api/java/util/ArrayList.html) the other `ArrayList` functions to determine how to add and remove items from the `ArrayList`.  In this function, write a loop to generate `N` random numbers and add them to your `ArrayList`.  For example, you can use your `ArrayList` as follows:

```java
arr.get(i) // this is equivalent to arr[i] for a traditional array
arr.add(x) // appends the value x - you'll use this one in your generateRandomArray function!
arr.remove(i) // remove the item at index i
arr.toString() // this lets you print the array values in a System.out.println statement!
arr.size() // this returns the number of elements in the array, which is equivalent to arr.length for a traditional array
```

Return the `ArrayList` you just created, and now you can generate random values from your `main` function!

### Step 1: Searching the Array for the Smallest Item
First, linearly search the array to find the index of the smallest item.  Remove the lowest item from the array, and print it.  You can print an `ArrayList` by calling `.toString()` on the `ArrayList` variable, and printing that.  

#### Finding the Item 
To find an item in an array, you can iterate over the array and use a conditional to check its value.

![Searching an array](../files/manim/output/ArraySearch.gif)

#### Finding the Smallest Item
Searching for the smallest item in an array is similar to searching an array, except that you don't have a specific key that you're looking for.  Instead, keep track of the smallest key value you've seen in the array so far, and update it if the current array item is smaller.  Choose an initial value for `key` that is so large that even the first item will seem smaller.

![Searching an array](../files/manim/output/ArraySearchLowest.gif)

Once you have found the smallest item, return its index to `main`, and remove the item from the `ArrayList` using that index.  **Question: why must your return statement be at the very end of this search function, and not anywhere else?**

**Hint:** You'll need initial values for the variables representing the smallest value and the position of the smallest value in the array.  One idea is to set these to the first position and value of the array, which would assume that the first value is the "one to beat."  **Which index (and value) correspond to the first element of the `ArrayList`?**

### Step 2: Counting the Number of Iterations
In addition, count the number of times your loop iterates to find the smallest item.  You can use an `int` counter that you increment each time you execute the loop.  Following the loop, print out the count of the number of times you execute inside a loop.

Put all of the above code into a function, and you will call that function from `main()`. 

### Step 3: Calling This Function and Plotting Your Results
Within `main()`, call this function several times, each with a different sized array.  You will plot the number of steps that were needed against the size of the array.  You can use a loop with a random number generator to generate scores.  I suggest creating a function that generates and returns an `ArrayList<Double>`, in which you pass the desired size of the array as a function parameter.  The function then uses a random number generator to fill the array and return it.  Then, you can call this from `main()` within a loop, so that you try it multiple times without having to copy and paste your code!

To plot your results, you can copy or type the iteration counts you receive into Microsoft Excel and generate a line graph.  Your first column will be the size of the array that you used, and your second column will be the number of iterations that were required to find the smallest element in that array.  Thus, your x-axis will be the size of the array, and your y-axis will be the number of iterations.  What do you notice about the shape and direction of this graph?

### Step 4: Unit Tests
Write unit tests to verify that your program works!

## What to Turn In

1. Upload one exported NetBeans project ZIP, once, on the Canvas submission page for this lab. This page does not set file names, so name your files clearly and use the same convention throughout.
2. Inside the ZIP: your `.java` source files, your unit test file, and your plot of iterations against array size, either as the Excel file or as an image of the graph.
3. A `README`, saved before you export, that answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
5. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Each submission must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**
