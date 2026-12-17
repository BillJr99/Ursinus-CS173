---
layout: assignment
permalink: /Labs/TreasureHunt
title: "CS173: Intro to Computer Science - 2D Array Board Game"


info:
  coursenum: CS173
  points: 100
  goals:
    - To represent and manipulate a grid of values in a 2D array
  rubric:
    - weight: 6
      description: "Part 1: board.txt holds a grid of 1s and 0s"
      preemerging: "No board file is included"
      beginning: "The file exists but is not a grid of 0 and 1 values, or is not named board.txt"
      progressing: "The file is a grid of 0 and 1 values, but rows have uneven length or the grid is only a few cells"
      proficient: "board.txt in the project is a grid of space-separated 0s and 1s with the same number of values on every row (for example, 8 by 8)"
    - weight: 14
      description: "Step 2: read the file into a 2D array"
      preemerging: "The file is not read"
      beginning: "The file is read but the values are not stored in a 2D array"
      progressing: "Values are stored in a 2D array but the shape is wrong or parseInt is missing for one case"
      proficient: "A while loop reads each line, split breaks it into values, Integer.parseInt converts them, and they fill a 2D array of the correct shape"
    - weight: 6
      description: "Step 3: prompt for x and y and do not show the board"
      preemerging: "The user is never asked for a position"
      beginning: "The user is asked for a position, but the board contents are shown"
      progressing: "The user is asked and the board is hidden, but positions outside the board crash the program"
      proficient: "The user is asked for x and y each turn, the treasure board stays hidden, and out-of-range positions are handled"
    - weight: 7
      description: "Scoreboard array"
      preemerging: "No scoreboard array is used"
      beginning: "A scoreboard exists but has a different shape from the board"
      progressing: "The scoreboard has the same shape as the board, but is not initialized to -1"
      proficient: "A second 2D int array with the same shape as the board starts at -1 for unknown squares and is updated as squares are uncovered"
    - weight: 14
      description: "Print the grid: star, count, or X"
      preemerging: "No grid is printed"
      beginning: "The grid is printed, but with the board contents or all stars"
      progressing: "The grid prints stars and counts, but X is missing or wrong for treasure"
      proficient: "After each turn the grid shows * for unknown, the adjacent-treasure count (0 to 8) for uncovered blanks, and X for an uncovered treasure"
    - weight: 10
      description: "Count adjacent treasures"
      preemerging: "Counts are not computed"
      beginning: "Counts are computed in only one direction, or are wrong for most squares"
      progressing: "Counts are right for interior squares but crash or are wrong on edges or corners"
      proficient: "Counts include all 8 neighbors and are right for interior, edge and corner squares without going out of bounds"
    - weight: 7
      description: "Scoring: 100 for treasure, 1 for blank"
      preemerging: "No score is kept"
      beginning: "A score is kept but the values are wrong"
      progressing: "Score values are right but the score is not shown or is not reset between games"
      proficient: "Uncovering a treasure adds 100, a blank adds 1, and the final score is printed"
    - weight: 7
      description: "Game ends when only treasure squares remain"
      preemerging: "The game never ends or ends after one turn"
      beginning: "The game ends, but not at the right time (for example, ends when treasure is hit)"
      progressing: "A function checks for unexplored non-treasure squares, but returns the wrong value in one case"
      proficient: "A boolean function checks the board and scoreboard for any unexplored non-treasure square, and the loop ends when only treasure remains"
    - weight: 4
      description: "README answers to the written questions"
      preemerging: "The README has no answers to the bolded or listed questions"
      beginning: "The README answers fewer than half of the questions, or the answers are one-word guesses; questions: which additional functions you would write"
      progressing: "The README answers most of the questions with correct reasoning, but one is missing or incomplete; questions: which additional functions you would write"
      proficient: "The README answers every question correctly in full sentences that show your reasoning; questions: which additional functions you would write"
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
      beginning: "You left out one required file, or a file is empty or does not open; expected: the exported project ZIP, the .java source file(s), board.txt and the saved README"
      progressing: "You included every required file and each one opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the .java source file(s), board.txt and the saved README"
      proficient: "You included every required file, complete and opening; expected: the exported project ZIP, the .java source file(s), board.txt and the saved README"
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
      beginning: "Some of your required names are wrong or missing (the board file board.txt), or the other names follow no consistent convention"
      progressing: "Your required names are exact, and your other names are descriptive and mostly consistent, with a few unclear ones"
      proficient: "Every one of your required names is exact (the board file board.txt), and every other name is meaningful and follows one convention you chose, applied consistently, including your file names"
    - weight: 5
      description: "Documentation"
      preemerging: "You included no README and no comments or Javadoc"
      beginning: "Your README or comments are thin: the README does not say how to run the program, or your comments only restate the code"
      progressing: "Your README and comments cover most of what is needed, with one gap (for example, a function without a Javadoc comment, or no instructions for running)"
      proficient: "Your README describes what you did, how you did it and how to run the program, and every function has a Javadoc comment with its parameters and return value"
  readings:
    - rtitle: "Arrays Activity"
      rlink: "../Activities/Arrays"     
    - rtitle: "2D Arrays Activity"
      rlink: "../Activities/2DArrays"          
    - rtitle: "File I/O Activity"
      rlink: "../Activities/FileIO" 
  questions:
    - "What additional functions would you write to help you to solve this problem?"
    
tags:
  - arrays
  - 2darrays
  - fileio
  
---

In this lab, you will create a text file representing a 2D grid, open and read that file into a 2D array, and then play a game with the user to search the array for hidden treasures within the text file.

## Background: Minesweeper
The rules of our game will be somewhat like the classic game Minesweeper, in which the user searches for hidden "mines" on a 2-dimensional grid by uncovering squares on the grid one-by-one.  When a square is uncovered, it either contains a "mine" or is empty.  If it contains a "mine," the game is lost.  If the mine is empty, a number is displayed on that square indicating how many "mines" are found on adjacent squares.  This is illustrated in the image below:

<a title="Brandenads, CC BY-SA 4.0 &lt;https://creativecommons.org/licenses/by-sa/4.0&gt;, via Wikimedia Commons" href="https://commons.wikimedia.org/wiki/File:Kmines_Expert_Game_with_Numbers_1-8.png"><img width="512" alt="Kmines Expert Game with Numbers 1-8" src="https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/Kmines_Expert_Game_with_Numbers_1-8.png"></a>

## What to Do

### Part 1: Creating a Game Board
Begin by creating a text file containing the treasures in your game.  To do this, create a file that represents a 2-dimensional grid, as shown below.  No specific size or shape is required, but this example represents an 8-by-8 grid.  Each entry is either a `1` or a `0`, indicating that the square contains a treasure, or does not.

```
0 1 1 0 0 1 0 1
0 0 0 0 0 0 1 0
1 0 0 0 1 0 0 0
0 0 0 1 0 0 0 0
0 0 0 0 0 0 1 1
1 0 0 1 0 1 1 1
0 0 0 0 1 0 0 0
1 0 0 1 0 1 0 0
```

Save this file into your project as `board.txt`.  

#### Adding a File to Your Project
If you'd like to create a file, say, `board.txt`, and add it to your project, you can click on the `Files` tab above your project in NetBeans, then right click on your project folder, choose `New`, and `Other`.  In the window that appears, select `Other` and `Empty File` to create a blank text file.  When you click Next, it will ask you for a file name, where you can specify `board.txt` or a name of your choice!

### Step 2: Reading the File into an Array
Begin by reading this file into your program.  Refer to the [File I/O Activity](../Activities/FileIO) for details on reading a file using a `Scanner`.  You'll end up with a nested loop here: a `while` loop to read your file (one line at a time), and one loop to iterate over each of the values you obtained by calling `line.split()`.

#### Splitting each Line of the File to Read Each Number within the File
You have a few options for reading the file, but I suggest reading the input one-line-at-a-time, and using the `String.split()` method to break each line into an array of its individual values.  You can split a String like this:

```java
String str = "The quick brown fox";
String[] words = str.split(" "); // words contains {"The", "quick", "brown", "fox"}
```

If your values are numeric (like they are in this lab!), you can convert each value to an `int` as follows:

```java
String str = "9 6 4 1 2 3 4 2"; // you will read this from your Scanner via a while loop!
String[] values = str.split(" ");
for(int i = 0; i < values.length; i++) {
  String value = values[i];
  int numericValue = Integer.parseInt(value);
  // you can set your array element to this value here
}
```

### Step 3: Play the Game
Prompt the user to enter an `x` and `y` position on the board.  Don't actually show the user the board contents!  Instead, print out a grid as follows:

- A star character for an unknown square
- For each uncovered square, print out a number representing how many adjacent squares contain a treasure tile
- A letter X for an uncovered tile that contains a treasure

Each time the user uncovers a treasure tile, award the user 100 points.  Each time the user uncovers a blank tile, award them 1 point.  The goal is to finish the game with as few points as possible (that is, lower scores are better!).

#### Determining the Location of the Treasure

There are several ways to solve this problem.  I suggest creating a second array of `int` values, with the same shape as your game board (that is, a 2D array with the same number of rows and columns as your board).  Let's call this new array your scoreboard.  Initially, set all the values inside this array to `-1`, which we will interpret to mean a square that has not been uncovered yet.  When the user uncovers a tile, check your original game board to see if it is a `0` or a `1`.  If it is a `1` (containing a treasure), set the corresponding position in the scoreboard to some value, let's say a `9`.  We'll use this value to mean that a treasure was uncovered.  Otherwise, the original board contained a `0`: when this happens, loop over the 8 squares adjacent to the uncovered square, and count how many of these squares contain a `1`.  This value can only be between `0` and `8` (which is why I chose `9` for the treasure square value, and `-1` for an unexplored square!).  Store this value on your scoreboard.

Then, when you print your board, you can just look at your scoreboard.  For each value in the scoreboard, if you see a `-1`, you can print a star character (meaning unexplored), if you see a value between `0` and `8`, you can print that number, and if you see a `9`, you can print a letter `X`.

Repeat this process until only treasure squares remain on the board.  You might write a function that checks if non-treasure squares remain uncovered, and return a `boolean` to let you know.  You will need your original board and your scoreboard: return `true` if there is at least one unexplored square on the scoreboard that still contains a `0` on the original board: your game loop will continue as long as this function returns `true`.

## What to Turn In

1. Upload one exported NetBeans project ZIP, once, on the Canvas submission page for this lab. This page does not set file names, so name your files clearly and use the same convention throughout.
2. Inside the ZIP: your `.java` source file or files and your `board.txt`.
3. A `README`, saved before you export, that answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
5. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Each submission must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**
