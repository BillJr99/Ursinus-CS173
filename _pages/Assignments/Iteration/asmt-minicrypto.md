---
layout: assignment
permalink: /Assignments/MiniCrypto
title: "CS173: Intro to Computer Science - Public-Key Cryptography"


info:
  coursenum: CS173
  points: 100
  goals:
    - To implement mathematical theory in the Java programming language
    - To apply library functionality from external jar files and build upon existing functionality
    - "To implement algorithms that iterate over characters in a <code>String</code> and over elements in an array"
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Working start"
        one: "Little or no code runs yet."
        two: "Part of the program runs, for example primes are found, but no keys are made."
        three: "Primes are chosen and a key pair is generated and printed on a simple case, and you can show it."
      - description: "Questions for feedback"
        one: "No questions or notes."
        two: "A question or a blocker is described, but not what you tried."
        three: "Specific questions about what is hard, with what you already tried."
      - description: "Submitted on time"
        one: "Not submitted by the first-draft due date."
        two: "Submitted late, after the due date but before the final deadline."
        three: "Submitted by the first-draft due date."
      - description: "Documentation"
        one: "No comments and no README or notes."
        two: "Some comments or a short README, but not both, or they do not say how to run it."
        three: "Functions have Javadoc comments and a short README says what works so far and how to run it."
      - description: "Files and organization"
        one: "Most of what the directions ask for is missing (the source code and a short README)."
        two: "Most files are present but the layout is messy, or there is build output or an old copy mixed in."
        three: "The files the directions ask for are present (the source code and a short README), neatly laid out, with nothing extra."
      - description: "Naming"
        one: "Names are meaningless throughout."
        two: "Some names follow the Style Guide and some do not."
        three: "Functions, variables and files follow the Style Guide and the directions."
  rubric:
    - weight: 7
      description: "Step 1: Choosing prime numbers A and B"
      preemerging: "A and B are not chosen, or are not prime."
      beginning: "A and B are chosen but are not both 2 to 3 digits, or primality is not tested."
      progressing: "A and B are 2 to 3 digit primes tested by trying divisors, but the test is wrong at an edge (for example, the loop bound)."
      proficient: "A and B are 2 to 3 digit primes, tested with a loop that checks that no k from 2 to N-1 divides N, and C = A times B is larger than 127."
    - weight: 9
      description: "Step 1: Generating and printing the key pair"
      preemerging: "No key pair is produced."
      beginning: "Some values (such as C) are computed but E or D is missing or wrong."
      progressing: "M, E and D are computed with the RSAMath helpers, but the public key (E, C) and private key (D, C) are not clearly printed, or one value is off."
      proficient: "A key generation function computes C, M = (A-1)(B-1), E (coprime to M) and D (modular inverse of E), prints the public key (E, C) and private key (D, C), and main tests it."
    - weight: 8
      description: "Step 2: Encrypt function"
      preemerging: "There is no encrypt function."
      beginning: "An encrypt function exists but ignores the key parameters or does not return a value."
      progressing: "encrypt takes E and C and returns the encrypted value with RSAMath.endecrypt, but it does not print it or fails on some values."
      proficient: "A function takes a value and the public key (E, C), returns the encrypted value using endecrypt, and the value is printed."
    - weight: 8
      description: "Step 2: Encrypting a message one character at a time"
      preemerging: "The message is not encrypted by the program."
      beginning: "Only part of the String is encrypted, or characters are not converted to ASCII values."
      progressing: "Each character is cast to its ASCII value and encrypted in a loop, but with an off-by-one error, or with your own key instead of the partner's."
      proficient: "A loop visits every character of the String, casts each to its ASCII value, encrypts it with the partner's public key, and prints the encrypted values to share."
    - weight: 7
      description: "Step 3: Decrypt function"
      preemerging: "There is no decrypt function."
      beginning: "A decrypt function exists but does not use the private key parameters."
      progressing: "decrypt takes D and C and returns the decrypted value, but it is wrong for some values, or the value is not printed."
      proficient: "A function takes a value and the private key (D, C), returns the decrypted value using endecrypt, and the value is printed."
    - weight: 8
      description: "Step 3: Decrypting your partner's message with a loop"
      preemerging: "No message is decrypted."
      beginning: "Some values are decrypted, but not in a loop or not to characters."
      progressing: "A loop decrypts the values and prints characters, but the stopping rule is awkward or not written down."
      proficient: "A loop reads each encrypted long, decrypts it with your own D and C, casts it to a char, builds the message, exits with a stopping rule you chose, and the README writes that rule down."
    - weight: 6
      description: "Testing: round trip with your own keys"
      preemerging: "No tests were written."
      beginning: "A single encrypt and decrypt is shown, but nothing is asserted."
      progressing: "Test cases assert that encrypting with the public key and decrypting with the private key returns the original, but the reverse (private then public) is missing."
      proficient: "Test cases assert that encrypt-then-decrypt returns the original for several values, and that private-then-public also works, so the keys are shown to be inverses."
    - weight: 4
      description: "Summary: sharing keys and messages"
      preemerging: "No public key was shared and no message was exchanged."
      beginning: "Only one part of the exchange was done (a key shared, but no message)."
      progressing: "A public key was shared and a message was encrypted to a partner, but the received message was not decrypted."
      proficient: "Your public key (E, C) was shared with D kept private, a message was sent to a partner, and the one you received was decrypted and reported in the README."
    - weight: 4
      description: "Written questions answered in the README"
      preemerging: "The bolded questions are not answered."
      beginning: "A few are answered, with the others missing."
      progressing: "Most are answered, but one is missing or wrong (for example, why cracking a real key is hard)."
      proficient: "Every bolded question is answered correctly, including how you chose to stop the decryption loop and why breaking a large key is impractical."
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days after the due date, so most of the late penalty applies, or the deliverable had already closed."
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)."
      progressing: "Submitted 1 to 2 days after the due date (10 or 20 percent late penalty)."
      proficient: "Submitted by the due date, with the final version you meant to hand in."
    - weight: 3
      description: "Submission logistics"
      preemerging: "Submitted in the wrong place or in a format that cannot be opened (a ZIP export of your project from the IDE, with your README saved before exporting), or no submission can be found."
      beginning: "Submitted in the right place, but more than one thing is wrong, such as the wrong file type, several competing submissions, or a file that does not open."
      progressing: "Submitted as directed (a ZIP export of your project from the IDE, with your README saved before exporting) with one small slip, such as an extra duplicate submission or one file that needed a second try."
      proficient: "Submitted once, in the right place and format (a ZIP export of your project from the IDE, with your README saved before exporting), and everything opens without any trouble."
    - weight: 4
      description: "Code documentation"
      preemerging: "Almost no comments, and functions have no Javadoc comments."
      beginning: "Javadoc style comments appear on some functions only, or comments only repeat the code line by line."
      progressing: "Javadoc style comments appear on every function, but non-trivial steps inside functions are not explained."
      proficient: "Javadoc style comments appear on every function (purpose, parameters, return value), and comments explain each non-trivial step."
    - weight: 3
      description: "README documentation"
      preemerging: "The README is missing or blank."
      beginning: "The README exists but is thin: it does not say what the program does or how to run each part, including what keys or messages you type in."
      progressing: "The README describes what you did and how, and how to run each part, including what keys or messages you type in, with one gap such as a missing explanation of a function."
      proficient: "The README describes what you did, how you did it, and how to run each part, including what keys or messages you type in, so a classmate could run your program from the README alone."
    - weight: 3
      description: "All required files included"
      preemerging: "Most required items are missing (the source code for key generation, encrypting and decrypting, the test cases, and the README (with the rsamath jar added to the project))."
      beginning: "Two or more required items are missing or will not open."
      progressing: "One required item is missing or does not open."
      proficient: "Every required item is present and opens: the source code for key generation, encrypting and decrypting, the test cases, and the README (with the rsamath jar added to the project)."
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "The submission is mostly clutter: build output, compiled files, IDE or OS files, old copies, or other people's work."
      beginning: "Several unneeded items are included, such as build or dist folders, class files, IDE settings, or duplicate copies of the project."
      progressing: "One or two small unneeded items are included, such as a single stray file or an old copy of one source file."
      proficient: "Only the required items are included: no build output, compiled files, IDE or OS files, duplicate or old copies, or secrets."
    - weight: 3
      description: "Organization"
      preemerging: "Files are scattered with no structure, and code is hard to follow because of inconsistent indentation and spacing."
      beginning: "Structure is partly there (separate functions for keys, encrypt and decrypt, with main last), but indentation or spacing is inconsistent in many places, or related items are in unrelated places."
      progressing: "Structure follows the directions (separate functions for keys, encrypt and decrypt, with main last) and code is indented and spaced consistently, with a few isolated slips."
      proficient: "Structure follows the directions (separate functions for keys, encrypt and decrypt, with main last); indentation, spacing and ordering of code are appropriate and consistent throughout."
    - weight: 3
      description: "Naming"
      preemerging: "Names are missing or meaningless (for example, single letters or default names such as Main2) throughout."
      beginning: "Many names break the directions or the Style Guide (key names E, D and C as the page uses them), or capitalization is inconsistent."
      progressing: "Names follow the directions and the Style Guide (key names E, D and C as the page uses them) with a few weak or inconsistent names."
      proficient: "Every name follows the directions and the Style Guide (key names E, D and C as the page uses them), is consistently capitalized, and says what the thing is or does."
    - weight: 3
      description: "Code quality"
      preemerging: "Prior code quality feedback and Style Guide standards are not reflected in the submitted code to a great extent."
      beginning: "Code conforms to several standards in the course Style Guide, and some progress from prior feedback is visible."
      progressing: "Code conforms to the Style Guide to a great extent, with a few identified areas of improvement (for example, more than one return in a function)."
      proficient: "Code substantially conforms to the Style Guide: one return per function, no repeated pasted code, and prior feedback is addressed."
    - weight: 10
      description: "Use of first-draft feedback"
      preemerging: "No sign that the first-draft feedback was read, and the revision does not mention it."
      beginning: "The feedback is mentioned, but the revision changes little."
      progressing: "The revision changes things in response to the feedback, and a short note says what changed and why."
      proficient: "The revision responds to the feedback throughout, and a short reflection says what changed, what did not, and why."
  readings:
    - rtitle: "Mini Crypto Activity"
      rlink: "../Activities/MiniCrypto"
    - rtitle: "Strings Activity"
      rlink: "../Activities/Strings"
    - rtitle: "Iteration Activity: For Loops"
      rlink: "../Activities/Iteration/For"      
    - rtitle: "Iteration Activity: While Loops"
      rlink: "../Activities/Iteration/While"      
    - rtitle: "Iteration Activity: Do Loops"
      rlink: "../Activities/Iteration/Do"      
      
tags:
  - strings
  - iteration
  - numeric
  
---

This assignment is adapted from Prof. Mongan's assignments in communications and introductory cryptography \[[^1], [^2], [^3]\], and from the CS Unplugged Public Key Encryption lesson module \[[^4]\].

[^1]: William M. Mongan. 2012. An integrated introduction to network protocols and cryptography to high school students (abstract only). In Proceedings of the 43rd ACM technical symposium on Computer Science Education (SIGCSE ’12). Association for Computing Machinery, New York, NY, USA, 664. DOI:[https://doi.org/10.1145/2157136.2157364](https://doi.org/10.1145/2157136.2157364)
[^2]: William M. Mongan. 2011. Networking Applications, Protocols, and Cryptography with Java. Google CS4HS Workshop at the University of Pennsylvania, Philadelphia, PA.
[^3]: William M. Mongan. 2012. Networking Applications, Protocols, and Cryptography with Java. Tapia Workshop at the University of Pennsylvania, Philadelphia, PA.
[^4]: Bell, Witten, and Fellows. 1998. Computer Science Unplugged - Public Key Encryption. Available at [https://classic.csunplugged.org/public-key-encryption/](https://classic.csunplugged.org/public-key-encryption/)

## RSAMath Library
The mathematics functions used in this assignment are provided in the jar file library [rsamath.jar]({{ site.baseurl }}/files/asmt-minicrypto/rsamath.jar).  First, download the jar to a location you'll remember.  To use this jar, after creating a Java project in NetBeans as usual, right-click on the project in your left project navigation pane (you can click the `Window` menu and select `Projects` if you don't see this), and click `Properties`, as shown:

![]({{ site.baseurl }}/images/netbeans/ProjectProperties.png)

Click the `Libraries` category on the left side of the window that appears.  Then click, the `+` sign next to the word `Classpath`, and click `Add JAR/Folder`, as shown:

![]({{ site.baseurl }}/images/netbeans/LibrariesAnt.png)

Finally, navigate to the jar file you downloaded earlier, and double click on it to add it to your project.  Click OK to close the window, and you're done!  

To see which functions are available in the RSAMath library, see the [Javadoc]({{ site.baseurl }}/files/asmt-minicrypto/doc/index.html).  The `RSAMath` class is implemented in the `cs4hs11.rsalibrary` package, which you can import in your program.  *If you get an error indicating that the RSAMath methods are not static, you can create an `RSAMath` object and then call the functions on the resulting object.*  Here is a listing of the methods you'll find in this library:

![RSAMath Library Methods]({{ site.baseurl }}/images/asmt-minicrypto/javadocs.png)


## Step 1: Encrypting Characters Using A Public/Private Key that We Create

### Generate a Public/Private Key Pair
Write a function to generate a public and private key pair and print these to the screen.  Write a `main()` function to test this functionality.

A number N is prime if no number from 2 to N-1 divides evenly into it.  That is, <span>\\((N (mod \; k)) \ne 0\\)</span> for all <span>\\(k \in [2, N-1]\\)</span>.

Once you generate those prime numbers (let's call them A and B), you can generate your public key (E, C) and private key (D, C).  Recall that the value C is shared between the public and private key, and that E and C are made available to others so that they can encrypt data to you.  Your private key (D, C) is needed to decrypt those values, so you must keep the value D a secret!

To generate your public key:

1. Choose two prime numbers A and B.  Make these prime numbers at least 2 digits in length, but no more than 3 digits.  In practice, the values are much larger, but this is a demonstration.
2. Compute <span>\\(C = AB\\)</span>.  Since the ASCII table contains 128 entries (numbered 0 through 127), C should be larger than 127, so that all these characters can be represented.  If you send messages with characters from the extended ASCII table, C should be greater than 255.
3. Compute <span>\\(M = \phi(C)\\)</span> by computing `(A-1)*(B-1)`.  This will be equal to the result of the `RSAMath.totient(C)` method if your values of A and B are prime.
4. Compute E, a value co-prime to M.  The `RSAMath.coprime(M)` method can help you do this.
5. Compute D, the modular inverse of <span>\\(E (mod \; M)\\)</span>.  The `RSAMath.mod_inverse(E, M)` method can help you do this.

Here is an example:

![Key Generator]({{ site.baseurl }}/images/asmt-minicrypto/genkey.png)

So, to get started, you can compute `E` as follows:

```java
// do this import at the very top
// import cs4hs11.rsalibrary.RSAMath;

long A; // assign this to a prime number, perhaps from the Scanner or by computing one via a function
long B; // assign this to a prime number, perhaps from the Scanner or by computing one via a function
long C = A*B;

RSAMath rsa = new RSAMath();
long M = (A-1)*(B-1); // equal to rsa.totient(C), but much easier to compute! 
long E = rsa.coprime(M);
```  

## Step 2: Communicating Secret Messages to a Partner Using Only Their Public Key
Now, write a program to input your partner's public key (you can use a `Scanner` to enter this from the keyboard), and your private key.  You can exchange keys via email, on Teams, or on the board.  Accept a `String` parameter, and for each character in the `String`, obtain its ASCII value and encrypt it with your partner's public key.  Send those encrypted values to your partner.

### Encrypting a Message to Your Partner Using Their E and C Key Values

Given a public key (E and C) as parameters, write a function to encrypt a given value, and return the encrypted value.  Print this value to the screen.

Here is an example:

![Encryption Example]({{ site.baseurl }}/images/asmt-minicrypto/encrypt.png)

The `RSAMath.endecrypt(X, E, C)` function will help you to do this, by encrypting the value X using the encryption key E and C.

Your loop to obtain each character from the String will look something like this:

```java
String msg = "This is a secret message!";
int i = 0;
while(i < msg.length()) {
    // get each character from the string - the first one will be the letter T, followed by h, and so on...
    char x = msg.charAt(i); 
    
    // TODO: encrypt this character and print the encrypted value to the screen
    
    i = i + 1;
}
```

If you'd like a shortcut, you can also write the above code using a `for` loop!  Notice how it combines the initial value of `i`, the stopping value `i < msg.length()`, and the increment instruction `i = i + 1`:

```java
String msg = "This is a secret message!";
for(int i = 0; i < msg.length(); i++) {
    // get each character from the string - the first one will be the letter T, followed by h, and so on...
    char x = msg.charAt(i); 
    
    // TODO: encrypt this character and print the encrypted value to the screen
}
```

Each encrypted value X will be the ASCII value of each character in a String.  You can iterate over the characters of the string, and obtain a char value representing each character in the loop.  A char is really an integer whose value is the ASCII value of that character.  So, you can obtain the numeric ASCII value of the character by casting the `char` to a `long` (a `long` is a whole number like an `int`, but it is double the size of an `int`):

`long asciiX = (long) x; // where c is a char`

## Step 3: Receiving and Decrypting a Message from Your Partner Using Your D and C Key Values

Similarly, accept a private key (D and C) as parameters, write another function to decrypt a given value, and return that decrypted value.  Print it to the screen as well.  

The procedure is similar to that used to encrypt a value.  The `RSAMath.endecrypt(X, D, C)` function will help you to do this, by encrypting the value X using the encryption key E and C.  

Here is an example:

![Decryption Example]({{ site.baseurl }}/images/asmt-minicrypto/decrypt.png)

<details>
  <summary>What do you notice about the encryption and decryption functions you just wrote?  (Click to reveal)</summary>
  
  They're exactly the same!  They only differ in the input parameters (what values are used for the keys).  This is because the mathematics results in the computation of the modular inverse of the value.  The same function can be used on two different problems!
  
</details>

Given a set of integers that are values encrypted by your partner using your public key, write a program that decrypts each of those values (using a loop!) and decrypt to the original secret message.  Decide on a way to determine when you are finished so that you exit the loop nicely.  Write down how you decided to do this!  **For example, you can read each encrypted `long` value from the user keyboard using the `Scanner`, and enter a negative number to indicate that you have finished reading.  Continue reading and decrypting characters in a loop `while` the input is not negative!**

The procedure to do this is similar to that used to encrypt each character, except that the value to be decrypted is the encrypted value of the ASCII value used before, and the key is the private key (D, C) associated with the public key that was used to encrypt it.  You can cast the ASCII value you obtain as a `long` back to a char, and either print it or concatenate it with a `String`.  

**Hint: You will encrypt data using your partner's public key values `E` and `C`, and decrypt usnig your own private key values `D` and `C`.  The values of `C` will not be the same, since they are for two different keys (your partner's and your own)!**

When you decrypt a secret message using your own private key, you'll get back a `long`, as follows:

```java
long decrypted = RSAMath.endecrypt(encrypted, D, C);
```

You can convert the `long` back to a `char` for printing as follows:

```java
char decryptedChar = (char) decrypted;
```

### Test the Public/Private Key Pair by Encrypting and Decrypting Using Your Own Public and Private Key
Write test cases that encrypt values using your public key, and decrypt them using your private key, and assert that the final decrypted value matches your original input.  Also try encrypting with your private key and decrypting with your public key, to ensure that the keys are proper inverses of one another.

## Summary

As a summary, here is what to do.  You might want to write separate programs (projects) for each of these, and export and submit each of them.  It's up to you!

- Generate a key to share with the class.  Share your `E` and `C` public key with the class, but keep your `D` private key value a secret that you will use later!
- Use someone else's public key (`E` and `C`) to encrypt a secret message to them, one character at a time.  You can loop over the characters of a `String` to do this.  Share your encrypted numeric values with that person.
- When someone shares a message with you, use your own private key (`D` and `C`) to decrypt them to characters, one by one, and print them to the screen.  What message did you get?  Note that this `C` is different than the one you used to encrypt something to your classmate in the prior step: you used their `C` value instead!  Here, you are using your own value of `C`.
- Take someone's public key (`E` and `C`) and compute `M` and `D` from it.  Did it match their private key?  Why is this hard to do with actual public keys on the internet?

## Extra Credit (10 Points Each)

### Extra Credit Part 1: Implement the RSAMath functions

Create your own versions of each of the functions in the RSAMath library given to you, and use those instead in your programs!

### Extra Credit Part 2: Breaking Someone's Private Key Using Only Their Public Key
Going back through the RSA algorithm, how did you compute your private key from your public key?  Since they are modular inverses of one another, you could compute the modular inverse of your partner's public key (E and C) to obtain their private key D.  

**Why is this too difficult to do in practice, when the key values are much larger?**

Since these are small keys, you can compute the Totient of C (<span>\\(M = \phi(C)\\)</span>) directly, or by computing <span>\\(M = (A-1)(B-1)\\)</span>.  Notice that these are essentially the same problem, since counting the values that are coprime to a number is effectively the same as searching for the two values that are not coprime - the factors A and B.    

Write and test a program to accept a public key.  To do this, compute your partner's private key from their public key, and test that you can obtain your own private key given your public key.  Print the private key to the screen and verify that it is correct with your partner.  This program should only accept E and C, the public key, as inputs.

Here is an example:

![Key Cracker]({{ site.baseurl }}/images/asmt-minicrypto/keycrack.png)

## What to Turn In

1. One exported NetBeans project ZIP, named `minicrypto-<lastname>.zip` (This page does not set a name, so use the pattern `<assignment>-<lastname>`). Upload it once on the Canvas submission page for this assignment.
2. Inside the ZIP: your source files for key generation, encrypting and decrypting, and your test cases.
3. A `README` that you saved before exporting. It answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. The `rsamath.jar` library is NOT included in the ZIP. Your README says where `rsamath.jar` must be added to the project.
5. Leave out: compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**

## A Note About Export Controls

Some governments, including the United States, have [export controls on cryptographic technologies](https://en.wikipedia.org/wiki/Export_of_cryptography_from_the_United_States). 
