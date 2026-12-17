---
layout: assignment
permalink: /Assignments/DNAMutations
title: "CS173: Intro to Computer Science - DNA Mutations"


info:
  coursenum: CS173
  points: 100
  goals:
    - To manipulate strings using the substring method
    - To apply string indexing in the context of iteration
    - To select and implement appropriate test cases to check boundary cases and potential off-by-one errors
    - To memory map strings on paper and to validate that mapping using the step debugger
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Parts 1 and 2 working"
        one: "Neither part runs."
        two: "One of the difference or insert functions works on the examples."
        three: "Both the difference and insert functions give the right results on the examples."
      - description: "Part 3 helper functions started"
        one: "No complement, reverse or antisense code yet."
        two: "One of complement or reverse exists, but it has errors."
        three: "Complement and reverse exist and give the right results on the examples, even if detectAntisense is not done."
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
        three: "Required names (the functions written so far) are right, and other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 8
      description: "Part 1: computes the percentage difference of two chains character by character, counting the difference in length, as a double"
      preemerging: "No difference function exists, or it does not compile or run"
      beginning: "It compares characters, but ignores the length difference or returns a count instead of a fraction"
      progressing: "It matches the examples ACCG with ACTG (0.25) and ACCG with ACCGT (0.2), but fails on an empty chain or on the second string being shorter"
      proficient: "It returns the right fraction as a double for equal lengths, either string longer, and empty strings, using the longer length as the divisor"
    - weight: 8
      description: "Part 2: inserts a subchain into a chain at a position"
      preemerging: "No insert function exists, or it does not compile or run"
      beginning: "It inserts in the middle only, and drops or repeats characters"
      progressing: "It matches insert(\"ACCG\", \"TT\", 2) giving ACTTCG, but fails at position 0 or at the end of the chain"
      proficient: "It returns the right string for the beginning, middle and end positions, using substring with no off-by-one errors"
    - weight: 6
      description: "Part 3, Step 1: returns a new string with each base replaced by its complement"
      preemerging: "No complement function exists, or it does not compile or run"
      beginning: "Some bases are swapped, but not all four (A and T, C and G)"
      progressing: "All four bases are swapped, but the original string is changed or the length differs"
      proficient: "ACAT becomes TGTA, every base is swapped, and a new string of the same length is returned"
    - weight: 6
      description: "Part 3, Step 2: returns a new string with the characters reversed"
      preemerging: "No reverse function exists, or it does not compile or run"
      beginning: "The string is returned, but only partly reversed"
      progressing: "The string reverses, with an off-by-one error at the first or last character"
      proficient: "ATCG becomes GCTA, loop bounds are correct at both ends, and a new string is returned"
    - weight: 5
      description: "Part 3, Step 3: computes the antisense by calling the complement and reverse functions"
      preemerging: "No antisense function exists"
      beginning: "An antisense is computed, but it repeats the complement or reverse code instead of calling those functions"
      progressing: "It calls both functions, but in the wrong order"
      proficient: "It calls complement and then reverse, so ACAT gives ATGT"
    - weight: 6
      description: "Part 3, Step 4: detectAntisense returns a boolean for whether the antisense of the sense appears in the chain"
      preemerging: "No detectAntisense function exists, or it does not compile or run"
      beginning: "It returns a result, but it searches for the sense or the complement instead of the antisense"
      progressing: "It searches for the antisense and passes the example, but fails when the antisense is at the very start or very end"
      proficient: "detectAntisense(\"ACATGCTATGTA\", \"ACAT\") returns true, and it returns false when the antisense is missing, including at the ends of the chain"
    - weight: 9
      description: "Part 4: removes all instances of a subchain without calling replace or replaceAll"
      preemerging: "No remove function exists, or it uses only replace or replaceAll"
      beginning: "It removes some instances, but skips matches that sit side by side or at the end"
      progressing: "It removes every instance in the examples with your own loop, but fails on one boundary case such as a match at the end of the chain"
      proficient: "remove(\"ACCGCC\", \"CC\") returns AG, using your own loop over substring comparisons that never reads past the end and skips each match"
    - weight: 12
      description: "Part 5: unit tests for each part, with more than one test per part and boundary cases at the beginning, middle and end"
      preemerging: "No unit tests are present, or they are only printed output in main"
      beginning: "Some tests exist in a unit test framework, but they are only one trivial case per part"
      progressing: "Each part has tests, but the boundary cases (beginning, middle, end) are missing for one or two parts"
      proficient: "Every part has more than one test, including beginning, middle and end cases, and the tests pass"
    - weight: 5
      description: "Answers the written questions in the README (substring indices, joining strings, changing hamburger to cheeseburger, the loop bound, and the test cases)"
      preemerging: "No answers to the questions are in the README"
      beginning: "Fewer than half of the questions are answered"
      progressing: "Most questions are answered, with one wrong or missing reasoning"
      proficient: "Every bolded question and each question listed on the page is answered correctly, with the paper index grid or its description"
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
      beginning: "A README is present but does not describe the program or how to run it, or comments exist for only a few functions; the README explains each function and how to run the tests"
      progressing: "A README describes what you did and how to use the program, and most functions have javadoc style comments, with one gap"
      proficient: "A README describes what you did, how you did it, and how to use the program, and every function has a javadoc style comment that says what it does, its parameters, and what it returns; the README explains each function and how to run the tests"
    - weight: 3
      description: "All required files included"
      preemerging: "Most of the items under What to Turn In are missing, or the submission does not open"
      beginning: "About half of the required items are present: the Java file with the functions, the unit test file, the README, and the exported project"
      progressing: "Every required item is present except one, or one required item is empty or will not open"
      proficient: "Every required item is present and opens: the Java file with the functions, the unit test file, the README, and the exported project"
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
      beginning: "Some required names are wrong or missing (the insert, remove, complement, reverse and detectAntisense functions and their test methods), or the other names follow no consistent convention"
      progressing: "Required names are exact, and other names are clear and mostly consistent, with a few unclear or inconsistent ones"
      proficient: "Every required name is exact (the insert, remove, complement, reverse and detectAntisense functions and their test methods), and all other names are meaningful and follow one reasonable convention of your choosing, applied consistently, including the names of the files you submit"
    - weight: 10
      description: "Use of first-draft feedback"
      preemerging: "No sign that the first-draft feedback was read, and the revision does not mention it."
      beginning: "The feedback is mentioned, but the revision changes little."
      progressing: "The revision changes things in response to the feedback, and a short note says what changed and why."
      proficient: "The revision responds to the feedback throughout, and a short reflection says what changed, what did not, and why."
  readings:
    - rtitle: "String Iteration Activity"
      rlink: "../Activities/Iteration/Strings"
    - rtitle: "Iteration with the for Loop"
      rlink: "../Activities/Iteration/For"
    - rtitle: "Strings Activity"
      rlink: "../Activities/Strings"
    - rtitle: "Arrays Activity"
      rlink: "../Activities/Arrays"      
    - rtitle: "Testing Activity"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-testing.md"
  questions:
    - "Given a <code>String</code> &quot;<code>Computing</code>&quot;, what beginning and ending indices would you pass to <code>substring</code> to retrieve the letters &quot;<code>put</code>&quot;?"
    - "Suppose you have a <code>String</code> <code>x = </code>&quot;<code>CS</code>&quot; and a String <code>y = </code>&quot;<code>173</code>&quot;.  How would you create a <code>String z</code> that combines the two strings to be <code>CS 173</code> without re-typing <code>CS</code> or <code>173</code>?"
    - "Suppose you have a <code>String x = </code>&quot;<code>hamburger</code>&quot;, and you wish to change it to &quot;<code>cheeseburger</code>&quot;.  What calls to <code>x.substring()</code> would allow you to do this?"

tags:
  - strings
  - arrays
  - iteration
  - testing
  - debugging
  
---

[Nucleic Acid (NA) Sequences](https://en.wikipedia.org/wiki/Nucleic_acid_sequence) like DNA and RNA are organic chains of phosphates and sugars that encode that encode genetic information about living things.  These chains mutate in various ways through reproduction and as a result of cellular damage (for example, through UV from sunlight).  We represent the four DNA nucleotide bases as (A)denine, (C)ytosine, (G)uanine, and (T)hymine, using the letters A, C, G, and T, respectively.  An example DNA chain might be represented as AATCC.  Here is an example RNA chain from [Wikipedia](https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/RNA-codon.png) (which uses additional nucleotide bases such as (U)racil, represented by the letter U).

![An RNA Chain from Wikipedia](https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/RNA-codon.png)

In this assignment we will restrict ourselves to DNA bases A, C, G, and T.  Each of these bases has a complement, as follows:

- The complement of A is T (and vice-versa)
- The complement of C is G (and vice-versa)

A substring of DNA bases (for example, ACTG) might appear later in the chain in the form of its complement, in reverse.  That is, the complement of ACTG is TGAC (the A became a T, the C became a G, the T became an A, and the C became a G).  In this example, ACTG is referred to as a sense, and its reversed complement is called an antisense.  When we reverse TGAC, we obtain CAGT, and this is the antisense of the sense ACTG.  A DNA chain with this sense/antisense pattern might be represented as ACTG...CAGT (with zero or more additional bases occurring in the middle).

## Part 1: Detecting Differences in NA Chains
Given two strings, compute their percentage difference, character by character.  If the lengths are different, the difference of their lengths count as differences as well.  For example, "ACCG" and "ACTG" would differ by 25%, because 1 character is different out of the 4.  "ACCG" and "ACCGT" would differ by 20%, because 1 character is different out of a possible 5 (the length of the largest string).  This can be represented as a `double` (for example, 0.25 for 25%, and 0.2 for 20%).

## Part 2: Inserting a Chain
Given an NA chain string, an NA subchain, and a position, insert the subchain into the chain.  For example, `insert("ACCG", "TT", 2)` would return "ACTTCG" (recall that the indices start at 0, so the TT occupies position 3 and 4 in the string, which are indices 2 and 3.

## Part 3: Detecting an Antisense
Next, write a function to search one NA chain for the existence of an antisense.  As a parameter, pass the sense chain whose antisense you are searching for.  Return a boolean if you find it.  This function will need to call two other functions - one to compute the complement of the sense (the "antisense"), and next function to reverse that antisense chain string.  If you do those two things first, detecting the antisense becomes a simpler matter of searching one string for another.

### An Example
For example, `public static boolean detectAntisense(String chain, String sense)` should compute the complement of `sense`, reverse the variable `sense`, and then search for `sense` in `chain`.  As a specific example, 

`detectAntisense("ACATGCTATGTA", "ACAT");`

should compute the complement of the sense `ACAT` (which is `TGTA`), and then reverse it to obtain the antisense (which is `ATGT`).  Finally, return `true` if the antisense `ATGT` is found in the `chain` (which is `ACATGCTATGTA`) -- and in this case, it is (so we return `true`)!

You can use the string `indexOf()` method to search for one String inside another.  If `indexOf` returns `-1`, meaning you did not find the antisense in the chain, return `false`.  Otherwise, return `true`.

### Looping over a String
To loop over every character of a string, you can loop as follows:

```java
for(int i = 0; i < str.length(); i++) {
    System.out.println(str.charAt(i)); // as an example, this prints every character in the string!
}
```

Or, to loop backwards (for example, to reverse a `String`), you can try this:

```java
String reversed = "";
for(int i = str.length() - 1; i >= 0; i--) { // why str.length() - 1?
    reversed = reversed + str.charAt(i); // append to the new String, one character at a time
                                         // from the end to the beginning of the original String
}
```

When manipulating string indices, it is very important to avoid off-by-one errors.  For example, the `substring(start, end)` method starts at the index `start` but ends at the index `end - 1`, which can be confusing.  Compounding the confusion is that string indices start counting at 0, like most arrays do.  From the [javadoc documentation](https://docs.oracle.com/javase/7/docs/api/java/lang/String.html#substring(int,%20int)) for `substring`, we see that the `substring(1, 5)` of "smiles" is "mile".  

If you are looping through your string, take care to stop searching not only prior to the end of the string (as you normally would), but at the point at which the substring you are searching for would run past the end of the string.  For example, if you are searching for "ACC" in "CGCTG", you could stop searching once you reach the "T", because there is no room for "ACC" to fit there.  Your loop terminating condition will be a value less than `chain.length()`, where `chain` is the sequence you're searching within (i.e., "CGCTG") - **what should it be instead (hint: it is related to `subchain.length()`, where `subchain` is the sequence you're searching for, i.e. "ACC")?**

Prior to writing your code, draw a grid representing the string you're searching for, and number the indices from 0 to the length of the string.  Then draw a grid representing the chain you're searching within (again, from 0 to the length of that chain).  Step through the search procedure on paper so that you can see the indices that you'll be working with.  **How do your indices relate to the lengths of the source and target subchains?**  This will provide you the answers you need to implement your algorithm!

### Part 3, Step 1: Computing the Complement of an NA Sense
Given an NA chain string, return a new string representing its complement.  This should be a string of the same length as the original; however, each character should be replaced with its complement.  That is, all the A's should be switched to T's (and vice-versa), and all the C's should become G's (and vice-versa).  So, the sense `ACAT` becomes `TGTA`.

**Question: why do you need to return a new string?  Since strings are represented as arrays of characters, why can't you manipulate the input string paramter directly?  Even if you could, why do you think it is a good idea to create a new string anyway?**

### Part 3, Step 2: Reversing the NA Sense
Given an NA chain string, return a new string of the same length but with all the characters reversed.  That is, "ATCG" becomes "GCTA".  You will reverse the complement of the sense that you computed in Step 1.  So, in our example, `TGTA` (the complement of the sense `ACAT`) becomes `ATGT`.

### Part 3, Step 3: Compute an Antisense
Using the two functions you just wrote to compute the complement and the reverse of a chain, write a function to compute the antisense of a given NA chain.  To do this, compute the complement of the chain, and then reverse it.  To do this, simply call the function you wrote for Step 1 to compute the complement, passing it the sense (not the original chain, but the sense you're searching for; for example, if your primary function is `detectAntisense("ACATGCTATGTA", "ACAT");`, you would compute this on `ACAT`); then, call your Step 2 function to reverse the result.

### Part 3, Step 4: Find the Antisense
Finally, determine if the antisense is located inside the chain.  So, in our example, you would search for `ATGT` in `ACATGCTATGTA`, because the sense you are seeking is `ACAT`.  You can use the `chain.indexOf()` to help you here - feel free to look it up to see how it works!

## Part 4: Removing a Chain
Given an NA chain string and an NA subchain, remove all instances of the subchain from the chain.  For example, `remove("ACCGCC", "CC")` would return "AG".

Note that Java Strings now have a method `replaceAll` that will do this for you.  I definitely encourage you to use this.  However, you may notice that these helper methods don't always exist across many of the string operations we're exploring here.  So, there is significant value in practicing with string indexing.  For full credit on this problem, implement your own replacement algorithm to accomplish this without calling a `replace` or `replaceAll` string method.  However, it would be a good idea to write a unit test that compares your results to a call to `replaceAll`, and you should feel both free and encouraged to do so!

So, to do this, you will need to read the `String` one character at a time, and determine whether the substring is equal to your subsequence.  Append the character to your result `String` if they don't match, and advance your loop counter if they do match (so that you skip those characters).  Notice that I'm not asking you to remove the characters directly from the original `String`!  Although you could do this, you will have to do some extra work to update your loop counter if you make a change to the `String`.

**Question: for the sequence `ACCGCC`, replacing the subsequence `CC`, what pairs of characters do you need to compare to `CC`?  For example, you would first check `AC`, but then what are the rest, and what are their substring begin and end indices? List out each pair of characters, and their indices.  These should give you a hint about how your loop will work.**

## Part 5: Testing

Write unit tests for each part of this assignment.  You will need more than one test case per part.  Your test cases should include boundary conditions (for example, inserting or removing to the beginning, middle, and end of a string).  Your goal is to uncover errors with your test cases.  Because of 0-indexing, and off-by-one errors, an algorithm can appear to work fine as long as you manipulate the middle of a chain, but then break when you are dealing with the beginning or end.  Even I made an error while completing this assignment that was only uncovered when I tried to execute it at the end of a chain.  These mistakes are very easy to make, and you should assume that your code contains these bugs.  Think of testing like a game: your goal is to cause your software to break (that's how we identify bugs to fix and make our software more robust!).  

**Question: What test cases would you write in order to try to do that?**

## What to Turn In

1. One exported NetBeans project ZIP (this page does not set a name, so name it clearly and use the same convention for every file you submit). Upload it once on the Canvas submission page for this assignment.
2. Inside the ZIP: the Java file with your insert, remove, complement, reverse and `detectAntisense` functions, and the JUnit test file for Part 5.
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**