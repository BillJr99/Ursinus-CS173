---
layout: assignment
permalink: /Labs/GridGame
title: "CS173: Intro to Computer Science - 2D Array Board Game"


info:
  coursenum: CS173
  points: 100
  goals:
    - To represent and manipulate a grid of values in a 2D array
  rubric:
    - weight: 7
      description: "Prompt for N and build an N by N board"
      preemerging: "The board size is fixed or no board is built"
      beginning: "The board size is asked but the board is not square or not N by N"
      progressing: "The board is N by N but empty squares are not set to 0"
      proficient: "The user types N, and an N by N int[][] is built with every empty square equal to 0"
    - weight: 10
      description: "Piece placement: back two rows for player one, front two rows for player two"
      preemerging: "Pieces are not placed"
      beginning: "Pieces are placed on the wrong rows or without prompts"
      progressing: "Pieces are placed on the right rows, but one rule is missed (for example, a value above the points remaining is accepted)"
      proficient: "Player one fills the back two rows and player two the front two rows with values the player enters, a value above the points remaining is refused, and placement stops when the player reaches their total"
    - weight: 6
      description: "Pieces belong to a player"
      preemerging: "Players cannot be told apart"
      beginning: "Ownership is stored but is not used"
      progressing: "Ownership is used for moves, but the true value of a piece is wrong in some case"
      proficient: "Ownership is stored (for example, negative numbers or adding 10), and it is removed when reading a piece's true value"
    - weight: 8
      description: "Turns: row, column and direction"
      preemerging: "There are no turns"
      beginning: "Only one player moves, or the program asks for a row and column but no direction"
      progressing: "Players alternate and give row, column and direction, but invalid input crashes the program"
      proficient: "Players alternate, each giving the row, column and direction of the piece to move, and the program checks the piece belongs to that player"
    - weight: 10
      description: "Move rules: one square in any direction"
      preemerging: "Pieces do not move"
      beginning: "Pieces move but not one square at a time, or not diagonally"
      progressing: "Moves work, but a move off the board or onto your own piece is allowed"
      proficient: "A piece moves one square in any of the 8 directions, only onto an empty square or an opposing piece, and a move off the board is refused"
    - weight: 10
      description: "Opposing pieces: the smaller piece is discarded and the stronger value becomes the sum"
      preemerging: "Two pieces can occupy the same square or nothing happens"
      beginning: "One piece is removed, but the choice of piece is wrong"
      progressing: "The smaller piece is removed and the stronger piece gains the sum, but a tie is not handled"
      proficient: "When a piece moves onto an opposing piece, the smaller one is removed, the stronger one becomes the sum of both values (for example, 8 onto 6 gives 14), and ties are handled"
    - weight: 7
      description: "printBoard after every turn"
      preemerging: "The board is never printed"
      beginning: "The board is printed as an array reference or in one line"
      progressing: "The board is printed as a grid but not after every turn"
      proficient: "printBoard prints each element of the board with a loop as a grid after every turn"
    - weight: 11
      description: "Read the board from gameboard.txt"
      preemerging: "The board is only entered by hand"
      beginning: "A file is read, but the file name is fixed or the values are not split"
      progressing: "The user is prompted for the file name and the file is read, but one row or column is wrong"
      proficient: "The program prompts for the file name, reads gameboard.txt one line at a time with split and parseInt, and builds the same board as typed entry"
    - weight: 3
      description: "Helper functions (readBoard, printBoard, move)"
      preemerging: "All code is in main"
      beginning: "There is one helper only"
      progressing: "Helpers exist but one has the wrong parameters or return value"
      proficient: "readBoard returns an int[][], printBoard takes the board, and move takes the board, a position and a direction and returns the updated board"
    - weight: 3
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
      beginning: "You left out one required file, or a file is empty or does not open; expected: the exported project ZIP, the .java source file(s), the sample gameboard.txt and the saved README"
      progressing: "You included every required file and each one opens, but one is incomplete (for example, a README that stops partway); expected: the exported project ZIP, the .java source file(s), the sample gameboard.txt and the saved README"
      proficient: "You included every required file, complete and opening; expected: the exported project ZIP, the .java source file(s), the sample gameboard.txt and the saved README"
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
      beginning: "Some of your required names are wrong or missing (the file gameboard.txt and the function names readBoard, printBoard and move), or the other names follow no consistent convention"
      progressing: "Your required names are exact, and your other names are descriptive and mostly consistent, with a few unclear ones"
      proficient: "Every one of your required names is exact (the file gameboard.txt and the function names readBoard, printBoard and move), and every other name is meaningful and follows one convention you chose, applied consistently, including your file names"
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
  - strings
  
---

In this lab, you will represent a board game grid as a 2-dimensional array, and prompt two users to interact with the board game according to a set of rules.

To begin, prompt the user for the size of the board game.  Your board will be an `N` by `N` square, so the user can type in an integer value for `N`.  Next, loop over each of the back two rows of the board for the first player, and the front two rows for the second player, and ask them to enter the value of each piece, between 1 and 9, on the board.  The sum of the pieces on the board can be no more than `10*N` for each player.  So, if `N==8`, each player has up to 80 points to allocate to their 16 pieces on the board, so the board might look like this when set up:

```
9 6 4 1 2 3 4 2
5 7 6 8 4 3 8 8
0 0 0 0 0 0 0 0
0 0 0 0 0 0 0 0
0 0 0 0 0 0 0 0
0 0 0 0 0 0 0 0 
7 5 1 4 4 3 5 3
7 8 9 5 2 3 7 7
```

A value of 0 represents that the square is empty.

Do not allow the user to enter a value that is greater than the number of points they have remaining, and when a player reaches their total, stop adding pieces to the board for that player.

You might consider how to determine which square is occupied by which player: for example, you could use negative numbers to represent on player and positive for another, or you could add 10 to the value of each square occupied by the second player (just be sure to un-do these when inspecting the true value of the player's piece!).  A better solution would be to create a second 2D array, and store the player number (1, 2, or 0 for an empty square) in each grid location corresponding to a square occupied by that player.

Now, take turns moving pieces on the board.  Prompt each player for the row and column of the piece they wish to move.  They can move one square in any direction (including diagonals) so long as the destination square is empty or contains a piece belonging to the other player.  Prompt the user for which direction they wish to move, and if it is a valid move, update the board.  Ask them to try again if they choose a location that it outside of the board, or that currently belongs to one of their own pieces.

If the destination square belongs to the opposing player, decide which of the two pieces has the greater value.  The piece with the smaller value is discarded from the board, and the stronger piece's value becomes the sum of the two pieces.  So, if a piece with value 8 moves onto a square that belongs to a piece with value 6, the 6 piece is removed, and the remaining piece value becomes 14.  If there is a tie (for example, two pieces with value 5), do not make the move, and the player's turn ends.  The game ends when one player has no remaining pieces on the board, or when no possible moves can be made (check for each of these conditions after each turn, and print a message and quit when this occurs).  Print out which player has won the game, if there is a winner.

### Printing the Board
After every turn, print the board to the screen in a grid pattern (like the example above).  Remember that you cannot print an array directly, but rather you'll need to print each element one-by-one.  You can do this with a loop!  I suggest writing a function called `printBoard` that accepts the board and prints it to the screen.

### Reading the Board Placement from a File
Asking the users to type in their piece values at the beginning is a lot of work!  It would be better to read this information from a file.  Create a file `gameboard.txt` that contains the game board in the format below, and prompt the user to enter the filename to read.  Then, read that file, and set up the game board array by looping over the text in the file.  

```
9 6 4 1 2 3 4 2
5 7 6 8 4 3 8 8
0 0 0 0 0 0 0 0
0 0 0 0 0 0 0 0
0 0 0 0 0 0 0 0
0 0 0 0 0 0 0 0 
7 5 1 4 4 3 5 3
7 8 9 5 2 3 7 7
```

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

Refer to the [File I/O Activity](../Activities/FileIO) for details on reading a file using a `Scanner`.  You'll end up with a nested loop here: a `while` loop to read your file (one line at a time), and one loop to iterate over each of the values you obtained by calling `line.split()`.  The inner loop is a for loop, so you'll have a counter variable, and that will be helpful when setting your board array (for example, `board[x][y] = numericValue;`).  **Which of these indices (x or y) corresponds to your inner loop counter?**  The outer loop is a `while` loop, so you don't have a counter for that other index variable, but you can make your own, and increment it each time through the `while` loop.

#### Adding a File to Your Project
If you'd like to create a file, say, `board.txt`, and add it to your project, you can click on the `Files` tab above your project in NetBeans, then right click on your project folder, choose `New`, and `Other`.  In the window that appears, select `Other` and `Empty File` to create a blank text file.  When you click Next, it will ask you for a file name, where you can specify `board.txt` or a name of your choice!

### Extra Credit (10 Points): Custom Rules

For extra credit, create three additional rules for your game that pertain to the array, and implement them on the grid.  For example, pieces whose value is equal to a certain value can move more than one square at a time, or can jump over occupied squares, or wins if there is a tie, *etc*.  Write down which rules you impelemented in your README.

## Helpful Hints: Listing Your Helper Functions

Think about what functions will help you to complete this lab.  For example, you might have functions like these (and more!):

- `readBoard`: a function that takes in a filename (`String`), opens the file, reads it, and creates the board.  It returns an `int[][]` 2 dimensional array of `int`.
- `printBoard`: a function that takes in the board (`int[][]`) and prints it to the screen using a [nested loop](../Activities/2DArrays).
- `move`: a function that takes in the board, the `x` and `y` coordinate to be moved, and the direction to move, and returns the board with the updates made to move the piece.

## What to Turn In

1. Upload one exported NetBeans project ZIP, once, on the Canvas submission page for this lab. This page does not set file names, so name your files clearly and use the same convention throughout.
2. Inside the ZIP: your `.java` source file or files (with `readBoard`, `printBoard` and `move`) and the sample `gameboard.txt`.
3. A `README`, saved before you export, that answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
5. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Each submission must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**
