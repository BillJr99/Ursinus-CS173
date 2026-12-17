---
layout: assignment
permalink: /Labs/TellAStory/HashMap
title: "CS173: Intro to Computer Science - Tell a Story with HashMaps"


info:
  coursenum: CS173
  points: 100
  goals:
    - "To use a <code>HashMap</code> to associate keys with values"
    - To use a loop to input validated user data
    - To search an array for a value, and determine if that value is contained by the given array
    - To loop over and print values from an array
  rubric:
    - weight: 9
      description: "Creates a HashMap called places that maps each room name to its narration, and prints the narration on entering a room"
      preemerging: "No places HashMap exists, or the program does not compile or run"
      beginning: "A HashMap exists, but it is not called places, or narrations are printed without looking them up"
      progressing: "places maps rooms to narrations and the narration prints, with one room missing a narration"
      proficient: "places maps every room name to a String narration, and the narration is looked up with get and printed each time you enter that room"
    - weight: 9
      description: "Creates a HashMap called moves that maps each room to an array of the rooms you can go to"
      preemerging: "No moves HashMap exists"
      beginning: "moves exists, but it holds only a few rooms or the wrong value type"
      progressing: "moves has an array for each room, with a key that is not in places or a room spelled differently"
      proficient: "moves has one String array for every key in places, and each array holds only keys that exist in places"
    - weight: 7
      description: "Has at least 5 rooms, and at least 3 of them offer a choice of at least 2 next locations"
      preemerging: "Fewer than 3 rooms"
      beginning: "3 or 4 rooms, or fewer than 3 rooms with a choice"
      progressing: "5 or more rooms, but only 1 or 2 have a choice of next locations"
      proficient: "At least 5 rooms, and at least 3 rooms each offer 2 or more possible next locations"
    - weight: 6
      description: "Includes a start key where the story begins and an end key where it ends, and prints the ending message"
      preemerging: "No start or end room exists"
      beginning: "A start room exists, but there is no end room or the story never ends"
      progressing: "Both rooms exist, but the closing message does not print after the loop"
      proficient: "The story begins at start, stops when the end key is reached, and an ending message prints after the loop"
    - weight: 9
      description: "Uses a loop and get(key), not a separate if statement for every room"
      preemerging: "The story is told with a separate if or else if for each room"
      beginning: "A loop is used, but it still has a block of code for each room"
      progressing: "A loop uses get(currentRoom) for the story, but with an unneeded condition or a loop type that does not fit"
      proficient: "An appropriate loop runs until currentRoom is end, and uses places.get and moves.get so adding a room needs no new code"
    - weight: 7
      description: "Prints the story narration and the list of possible moves from the current room"
      preemerging: "Neither the narration nor the moves print"
      beginning: "The narration prints, but the possible moves do not"
      progressing: "Both print, but the move list is not read from the moves HashMap or is unclear"
      proficient: "Each turn prints the narration and the possible next rooms, both read from the HashMaps"
    - weight: 9
      description: "Reads the next room with Scanner and loops until the entry is a valid move from the current room"
      preemerging: "The input is not read, or any text is accepted"
      beginning: "The input is read and checked, but an invalid entry ends the program or moves anyway"
      progressing: "Invalid entries are re-asked, but the check allows a room that is not in the current room's moves, or it breaks on capital letters"
      proficient: "The user is asked again until they enter a room in moves.get(currentRoom), and only then does currentRoom change"
    - weight: 5
      description: "Writes a contains(String[], String) helper that loops over the array and returns whether the value is in it"
      preemerging: "No helper exists"
      beginning: "A helper exists, but it does not loop over the whole array"
      progressing: "The helper works, but it returns early incorrectly or compares with == instead of equals"
      proficient: "The helper loops over every element, compares with equals, and returns true only when the value is present"
    - weight: 7
      description: "Includes a graph in the README of the rooms and the moves between them"
      preemerging: "No graph is present"
      beginning: "A graph is present, but it shows only some rooms"
      progressing: "All rooms are shown, but some moves are missing or do not match the code"
      proficient: "The graph shows every room and every move in the moves HashMap, so it matches the code exactly"
    - weight: 7
      description: "Answers the written questions in the README (does the end room need moves, get on a missing room, get with a different case)"
      preemerging: "No answers are in the README"
      beginning: "One question is answered without trying it"
      progressing: "Both listed questions and the end room question are answered, with one result not what the code does"
      proficient: "Every question is answered by running the code, and the answers say what happens (null for a missing key) and why"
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
      beginning: "A README is present but does not describe the program or how to run it, or comments exist for only a few functions; the README tells the reader how to play and lists the rooms"
      progressing: "A README describes what you did and how to use the program, and most functions have javadoc style comments, with one gap"
      proficient: "A README describes what you did, how you did it, and how to use the program, and every function has a javadoc style comment that says what it does, its parameters, and what it returns; the README tells the reader how to play and lists the rooms"
    - weight: 3
      description: "All required files included"
      preemerging: "Most of the items under What to Turn In are missing, or the submission does not open"
      beginning: "About half of the required items are present: the Java file, the README with the story graph and answers, and the exported project"
      progressing: "Every required item is present except one, or one required item is empty or will not open"
      proficient: "Every required item is present and opens: the Java file, the README with the story graph and answers, and the exported project"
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
      beginning: "Some required names are wrong or missing (the places and moves maps, the currentRoom variable, and the contains function), or the other names follow no consistent convention"
      progressing: "Required names are exact, and other names are clear and mostly consistent, with a few unclear or inconsistent ones"
      proficient: "Every required name is exact (the places and moves maps, the currentRoom variable, and the contains function), and all other names are meaningful and follow one reasonable convention of your choosing, applied consistently, including the names of the files you submit"
  readings:
    - rtitle: "Strings Activity"
      rlink: "../../Activities/Strings"  
    - rtitle: "Iteration with the while Loop"
      rlink: "../../Activities/Iteration/While"
    - rtitle: "Iteration with the do Loop"
      rlink: "../../Activities/Iteration/Do"
    - rtitle: "HashMaps Activity"
      rlink: "../../Activities/HashMaps"
  questions:
    - "What would happen if you tried to look up a room that does not exist in your <code>places</code> map?  Try it to be sure!"
    - "What would happen if you tried to look up a room called <code>middle</code> when your <code>places</code> map contains a room called <code>Middle</code> instead?  Try it to be sure!"
    
tags:
  - hashmaps
  - iteration
  - arrays
  - strings
  
---

In this lab, you will use `HashMap`s to tell a dynamic story.  

## Part 1: The Story
Create a `HashMap` called `places` that define the different places you can go in your story.  These will map to a `String`.  The key `String` is the name of the place.  The second `String` (the value at that key) is a narration of your story upon entering that location.  Print this narration to the screen.

Create another `HashMap` called `moves` that gives a list of possible places one can go given the current room.  This will map to a value that is an array or an `ArrayList` of `String` values, each of which is a room key from the `places` array.  For example, `moves.get("courtyard")` would contain the value `"classroom"` if one can go to the classroom from the courtyard.  `courtyard` and `classroom` should each be a key in `moves` and in `places`. Print out the list of keys and the names of those locations (you can look them up in the `HashMap`).  

Here is an example table illustrating what a `places` map might look like (note that each value is a `String`!):

|    key    |            value           |
|:---------:|:--------------------------:|
| start     | This is the starting room! |
| classroom | I am in a classroom!       |
| courtyard | Welcome to the courtyard!  |
| end       | The end!                   |

Here is an example table illustrating what a corresponding `moves` map might look like (note that each value here is a `String[]` array, and that the keys and values here are the same as the keys in the `places` map!):

|    key    |            value               |
|:---------:|:------------------------------:|
| start     | {"classroom", "courtyard"}     |
| classroom | {"start", "courtyard", "end"}  |
| courtyard | {"start", "classroom", "end"}  |
| end       | {}                             |

At the bottom of the page, you'll see a nice diagram illustrating this `moves` map.  **You should have at least 5 possible rooms, and at least 3 of those rooms should have a choice of at least 2 possible next locations.**

**Does your end room need a moves transition to other rooms?  Why or why not?  (You could map it to an empty array if you wanted).**

The user will enter the next location, and you will loop until reaching the `end` key.  Before setting `currentRoom` to the user's next room choice (that they just entered via the `Scanner`), look up the 
`moves` `HashMap` corresponding to `currentRoom`.  This will give you an array of `String`s, with each 
`String` containing a room that you can move to from the current one.  Loop over each item of this array
and determine if the user's room entry is in the set of valid moves.  If the user's choice is not in the set of moves corresponding to the current room, continue to prompt them in a loop until they enter a valid choice.  You might wish to write a function
to assist you with this:

```java
public static boolean contains(String[] roomMoves, String val) {
    boolean result = false; // assume the value is not in the array, and try to find it
    
    // TODO: Loop over each String in roomMoves
    
        // TODO: if the array element is equal to val, set result to true
        
    return result;
}
```

Finally, include a hash entry for `start` and `end` from which your story will begin and end.  Use an appropriate loop structure to terminate the story when the `end` key is reached.

The following template will help you get started:

```java
    // Before you begin, put the following 1 line at the top of your program, under the "package" line
    // import java.util.HashMap
    
    public static void main(String[] args) {
        // If Java gives you a "redundant type arguments" warning, you can ignore it!
        HashMap<String, String> places = new HashMap<String, String>();
        HashMap<String, String[]> moves = new HashMap<String, String[]>();

        // TODO: Create the list of rooms and narrations! 
        // (Keep the start room, and be sure to add an end room!)
        places.put("start", "You are in a large room.");
        places.put("middle", "You are in another room."); // you are welcome to change this, it's just an example!
        
        // TODO: What movements are possible between locations?  
        // Add an array here for each room!
        // There should be one key for every key in places above.
        // Here is an example for the "start" room - it goes to a room
        // ... called "middle" or to a room called "start." 
        // ... You can decide and add more rooms or change them here.
        // Note that the name of the room must match the name of the room
        // ... you used in the places HashMap above!
        String[] startMoves = {"start", "middle"}; 
        moves.put("start", startMoves);
        
        // Here, my example "middle" room can move to the starting 
        // ... room or to the end room; again, this is just an example!
        // ... You should have one of these blocks for each of your 
        // ... places rooms that you defined above.
        String[] middleMoves = {"start", "end"}; 
        moves.put("middle", middleMoves);

        // Where are we starting the story?  (Leave this alone!)
        String currentRoom = "start";
        
        // TODO: write a loop that continues until currentRoom is "end"
        // What kind of loop do you need here?
            // TODO: inside that loop, print out each room's 
            // ... story narration, and a list of possible moves 
            // ... from that room
        
            // TODO: then, still inside the loop,
            // ... prompt the user and read a string (scanner.nextLine()) that 
            // ... will be the next room, and repeat for that room!
            
            // TODO: The room the user picks should be in the places.get(currentRoom) array,
            // ... so that only valid moves are made!  Once you get the array from the moves 
            // ... HashMap given current room user just entered, loop over that 
            // ... array of moves and determine if the "next room" that the user just entered
            // ... is in that array.  If it is not, loop and ask the user to enter a room again
            // ... until they enter a room that is in the currentRoom moves array.
        
        // TODO: Don't forget to print the ending story message at the end!
        // ... after your currentRoom loop terminates
    }
```

Note that you should use a loop to scan over your keys to check which room you are in; that is, you should **not** have a separate `if` statement for every room that you are using!  Instead, you can use the `.get(key)` method of a `HashMap` variable to get the corresponding value.  For example:

```java
String story = places.get(currentRoom);      // gets the story associated with a room
String[] nextSteps = moves.get(currentRoom); // gets the set of next moves the user can take
```

**What happens if you call `places.get` with a room that doesn't exist in your program?**

### Summary: What To Do
1. Create a `HashMap` of places that your story will contain.  This will map a room location to the story narrative that should display when the user arrives in that room.  You can lookup this map based on the `currentRoom` variable, and print the resulting value, to tell the story!
2. Create a `HashMap` of moves that maps each place in the array of places that you can move to next.  You'll print the contents of this array after you print the story narrative, to invite the user to input where to go next.  **Hint: the place names must match the ones you used in the first map of story places!  This is case sensitive, so if you call a place `dorm` in the first `HashMap`, you must call it `dorm` in this one, too.**
3. Allow the user to enter one of these places to go to next.  Make sure that place is in the array of places that you can go from the current room.  If the user enters a place that is not in the set of valid places, continue asking the user where to go next.  **What kind of loop should you use for this? Hint: this loop should go inside your outer story loop!**
4. Repeat steps 1 through 3 until `currentRoom` is equal to `end`.  **Hint: Don't forget to print the story message that goes with the `end` place!  You may need to print this outside of the loop, if your loop terminates as soon as the `currentRoom` variable becomes `end`.**

### For Additional Context: Checking String Equality
To check if two `String`s are equal, you can do this:

```java
// if they're equal
if(str1.equals(str2)) {

}

// if they're not equal
if(!str1.equals(str2)) {

}
```

### For Additional Context: Printing an Array
You won't be able to `System.out.println` an array - so you'll need to print each item in a loop.  If you print an array variable directly, you might see an output like this: `[I@76ed5528`.  This means that the variable is an integer array beginning at memory address `0x76ed5528`.  Instead, you should print each value of the array, one element at a time.  That's exactly what a loop is for! Here's how to do it:

```java
// assuming you have a String[] possibleMoves array
// you will modify this for your own variables, of course!
for(int i = 0; i < possibleMoves.length; i++) {
    System.out.println(possibleMoves[i]);
}
```

## Part 2: Graphing Your Story Rooms and Move Transitions

**In your README, include a graph (either a drawing or in text is fine!) that shows the progression of your rooms from one to the next.**

Here is an example diagram from my story example above:

![Story State Diagram]({{ site.baseurl }}/images/lab-tellastory/state-diagram.png)

## Extra Credit (Up to 15%): Best Story Competition
Creativity is encouraged, but not required for a grade!  Let me know in your documentation if you'd like to demo your story to the class - I hope you do!  You will receive 7.5% extra credit for entering your submission, and the class will vote on their favorite story (the winner will receive an additional 7.5% extra credit).

## Extra Credit (10%): Conditional Rooms
Modify your program to have conditionals, in which your rooms print certain things depending on whether other conditions have been met.  For example, if you reach one room after visiting another, print something different in your story.

The `HashMap` does not tell you directly if you have visited a room - it just stores the data that goes with each room.  You can keep track of this in a number of ways: for example, with an integer that counts how many times you have visited a room.  Here's an example:

```java
// put this at the top of your program, 
// so that it initializes in the beginning of main()
int startRoomVisits = 0; 

// This goes in your loop, as you go from room to room!
if(currentRoom.equals("start")) {
    startRoomVisits = startRoomVisits + 1;
}
```

You can check these values inside your loop as well, and learn which room you have visited, and how many times you've been there (and what other rooms you've seen before).  If you have a lot of room, you might consider making an array or `HashMap` of these values to map them to the individual rooms for convenience!

## What to Turn In

1. One exported NetBeans project ZIP (this page does not set a name, so name it clearly and use the same convention for every file you submit). Upload it once on the Canvas submission page for this lab.
2. Inside the ZIP: your Java file. The graph of your rooms and moves (a drawing or text) goes in the README, not in a separate file.
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.
5. If you worked with a buddy, each of you submits your own ZIP, and your README names your buddy. Your submissions must still be substantially your own.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide]({{ site.baseurl }}/Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial]({{ site.baseurl }}/Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**