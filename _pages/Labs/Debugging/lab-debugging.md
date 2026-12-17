---
layout: assignment
permalink: /Labs/Debugging
title: "CS173: Intro to Computer Science - Using the Debugger"


info:
  coursenum: CS173
  points: 100
  goals:
    - To use the debugger to identify code bugs
  rubric:
    - weight: 8
      description: "Part 1: Breakpoint and watch"
      preemerging: "No breakpoint or watch is mentioned or shown."
      beginning: "A breakpoint is set, but at a different line, or no watch was added."
      progressing: "A breakpoint at line 25 and a watch are used, but the watch is not on ydiff / xdiff."
      proficient: "A line breakpoint at line 25 is set, the debugger pauses there, and a watch on ydiff / xdiff shows the value, as described in the README."
    - weight: 14
      description: "Part 1: Fix the slope bug"
      preemerging: "The program still prints 1 for the slope."
      beginning: "The code was changed but the slope is still wrong."
      progressing: "The slope is correct for the sample points but the fix is incomplete (for example, still wrong when the values do not divide evenly)."
      proficient: "The slope is computed correctly (the integer division bug is fixed with a double type or a cast) and prints the true slope."
    - weight: 8
      description: "Part 1: Explaining what happened"
      preemerging: "There is no explanation of the bug."
      beginning: "The README says there was a bug but not why."
      progressing: "The watch value and type are reported, and the cause is partly explained."
      proficient: "The README states the watch value and type, why it did not match what you expected, and what change fixed it."
    - weight: 18
      description: "Part 2: Find and fix the DebugSample2 bug"
      preemerging: "DebugSample2 is not fixed, or was not opened."
      beginning: "A change was made but the bug remains."
      progressing: "The error is fixed for the sample input but would fail on other inputs."
      proficient: "The error in DebugSample2 is found with the debugger and fixed so the program behaves correctly in general."
    - weight: 6
      description: "Part 2: Describing how the debugger found it"
      preemerging: "There is no description of how the bug was found."
      beginning: "The bug is named but not how the debugger was used."
      progressing: "The breakpoint or watch used is named, but without the values seen."
      proficient: "The README names the breakpoint, the watch, and the value that revealed the error."
    - weight: 12
      description: "Part 3: Two bugs posted on the discussion board"
      preemerging: "No bug was posted."
      beginning: "One bug was posted on the class activities discussion board."
      progressing: "Two bugs were posted but they are substantially similar."
      proficient: "At least two unique bugs from your own code were posted on the class activities discussion board."
    - weight: 6
      description: "Part 3: Posts describe type, error message and fix"
      preemerging: "Posts say nothing about the bug."
      beginning: "Posts say only that something broke."
      progressing: "Posts say whether each was a syntax or logic error, but lack the message or the fix."
      proficient: "Each post says whether it was a syntax or logic error, gives the error message, and says how it was fixed."
    - weight: 5
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days after the due date, so most of the late penalty applies, or the deliverable had already closed."
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)."
      progressing: "Submitted 1 to 2 days after the due date (10 or 20 percent late penalty)."
      proficient: "Submitted by the due date, with the final version you meant to hand in."
    - weight: 4
      description: "Submission logistics"
      preemerging: "Submitted in the wrong place or in a format that cannot be opened (a ZIP export of the project, with the README saved before exporting), or no submission can be found."
      beginning: "Submitted in the right place, but more than one thing is wrong, such as the wrong file type, several competing submissions, or a file that does not open."
      progressing: "Submitted as directed (a ZIP export of the project, with the README saved before exporting) with one small slip, such as an extra duplicate submission or one file that needed a second try."
      proficient: "Submitted once, in the right place and format (a ZIP export of the project, with the README saved before exporting), and everything opens without any trouble."
    - weight: 5
      description: "Documentation"
      preemerging: "No README and no comments."
      beginning: "A README exists but does not answer the bolded questions."
      progressing: "The README answers most bolded questions, and code has some comments."
      proficient: "The README answers every bolded question and describes what you did, and the fixed code is commented where you changed it."
    - weight: 4
      description: "All required files included"
      preemerging: "Most required items are missing."
      beginning: "Two or more items are missing, such as one of the two projects."
      progressing: "One item is missing."
      proficient: "Both fixed projects (DebugSample and DebugSample2) and the README are present and open."
    - weight: 4
      description: "Nothing extraneous"
      preemerging: "The submission is mostly clutter."
      beginning: "Several unneeded items, such as build folders or the original downloaded ZIP."
      progressing: "One unneeded item."
      proficient: "Only the fixed projects and the README are included; no build output, IDE files or duplicate copies."
    - weight: 3
      description: "Organization"
      preemerging: "There is no structure and indentation is inconsistent."
      beginning: "Both projects are mixed together."
      progressing: "Each project is separate, with minor formatting issues."
      proficient: "Each project is in its own folder, with consistent indentation and spacing."
    - weight: 3
      description: "Naming"
      preemerging: "Names are meaningless."
      beginning: "Some names follow the Style Guide."
      progressing: "Most names follow the Style Guide."
      proficient: "Project, file and variable names follow the Style Guide and make the two projects easy to tell apart."
  readings:
    - rtitle: "Debugging Activity"
      rlink: "../Activities/Debugging"
    - rtitle: "Debugging Video"
      rlink: "../Modules/Debugger/Module"
    - rtitle: "NetBeans Debugging Tutorial"
      rlink: "../NetBeans/Debugging"      
      
tags:
  - debugging
  
---

In this lab, you will practice using the debugger to identify and fix a bug in a piece of code.  

## Part 1: Using the Debugger

### Step 1: Download the Sample Project
Begin by downloading and opening [this NetBeans project](../files/lab-debugging/DebugSample.zip).  Once you open the project, it may be necessary to close and re-open NetBeans to refresh the project files.

This code attempts to compute the slope of the line connecting two Cartesian points.  Run the project.  You'll notice that the slope is `1`, although this is incorrect.

### Step 2: "Breaking" or Pausing the Program at a Certain Point
Set a Line Breakpoint at line 25 of the code, and start the debugger until it breaks at this line.  **Hint**: you may wish to refer to our [debugger tutorial](../NetBeans/Debugging) for guidance on using the features of the debugger.  

### Step 3: Adding a "Watch" to Inspect Variable Values
When you run the debugger and it pauses ("breaks") somewhere in the code.  A pane appears at the bottom of the window indicating the variable types and values.  Here, you can inspect the values of the variables in your program at this point in the execution.  You can also add new watches.  Click to add a new watch, and enter `ydiff / xdiff` as the watch expression.  Note that you can even watch expressions, not just variables!

### Step 4: Fix the Bug!
What is the value of this watch, and what is its type?  Does its value make more sense given the context of its data type?  What happened to cause this program to fail, and what can be done to fix it?  **Hint**: you may wish to refer to our discussion of [Data Types, Operators, and Expressions](../Activities/Expressions).  Fix the data types of the `xdiff` and `ydiff` inputs so that they divide as floating point values, rather than as integers.

Make the needed repair, then stop and re-run the debugger.  Check the watch expression `ydiff / xdiff` again and verify that it is working correctly.

If you would like to re-run the debugger from the beginning, you can stop the current debugging session (because it might think you are still paused at a breakpoint!) using the stop toolbar button at the top of your window, as shown below.  Then, you can start the Debugger using the `Debug` menu like before!

![]({{ site.baseurl }}/images/netbeans/debugging/debug-stopdebugger.png)

You can submit this project as usual, by adding your README and exporting the project to a ZIP file for submission.

## Part 2: Debugging to Find a Bug

Now, open [this NetBeans project](../files/lab-debugging/DebugSample2.zip), and use the debugger to find and fix the error in the program!

## Part 3: Bug Hunt

On the class activities discussion board, post at least two bugs that you've found in your own code.  Let us know whether it was a syntax error (a typo that prevented your program from running) or a logic error (a program that ran but did something you didn't expect).  Let us know the error message you received, what the problem was, and how you fixed it.  Each student that is the first to discover and report a unique bug will receive 3 points of extra credit on this lab, and up to 15 extra points total!

## Submission

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  In your README, answer any bolded questions presented on this page.  Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  You can submit multiple zip files, so feel free to export all your projects.

## Trivia

The first computer "bug" is attributed to Grace Hopper, when an actual bug was found in the circuitry of a system, causing the program being executed to fail!  Here's a picture from their engineering journal.

<a title="Courtesy of the Naval Surface Warfare Center, Dahlgren, VA., 1988., Public domain, via Wikimedia Commons" href="https://commons.wikimedia.org/wiki/File:First_Computer_Bug,_1945.jpg"><img width="512" alt="First Computer Bug, 1945" src="https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/First_Computer_Bug%2C_1945.jpg"></a>

Did you know that the most copied StackOverflow code snippet (as of 2018) [contained a bug that was only fixed 9 years later](https://www.zdnet.com/article/the-most-copied-stackoverflow-java-code-snippet-contains-a-bug/)?
