---
layout: assignment
permalink: /Assignments/Iris
title: "CS173: Intro to Computer Science - The Iris Dataset"


info:
  coursenum: CS173
  points: 100
  goals:
    - To use File I/O to read and process a text file dataset
    - To use arrays to process records of data 
    - To apply mathematical concepts in an algorithm
    - "To tokenize string data using the <code>split()</code> function"
  first_draft:
    description: "A short first draft, scored 1 to 3 in each category. Submit it by its due date and use the feedback in your final draft."
    rubric:
      - description: "Plan"
        one: "No plan yet."
        two: "A plan with gaps: some steps, but not how you will test them."
        three: "A clear plan: the steps, the data you need, and how you will check it works."
      - description: "Working start"
        one: "Little or no code runs yet."
        two: "Part of the program runs, for example the file is opened, but the rows are not yet split into values."
        three: "The file is read, blank lines are skipped, and rows are split into tokens on a simple case, and you can show it."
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
        one: "Your names ignore what the assignment specifies or are mostly single letters."
        two: "Some of your required names are right, but your other names are unclear or inconsistent."
        three: "Your required names (the functions and files the directions name) are right, and your other names are meaningful and follow one consistent convention."
  rubric:
    - weight: 8
      description: "Step 1: Reading the CSV file"
      preemerging: "The program does not compile or cannot open iris.data, so no rows are read."
      beginning: "The file opens but only some lines are read, or the path is not data/iris.data, so it fails on another machine."
      progressing: "A readCSV function reads every line of data/iris.data into an ArrayList, with one small flaw, such as the file not being closed."
      proficient: "A readCSV function takes the filePath (\"data/iris.data\"), reads every line with a Scanner into an ArrayList, and the lines print correctly as a test."
    - weight: 4
      description: "Skipping blank lines"
      preemerging: "Blank lines at the end of the file crash the program."
      beginning: "Blank lines are skipped in some cases but still cause an error or a bogus row."
      progressing: "Blank lines are skipped using strip() and length(), but a line of only spaces is mishandled."
      proficient: "Blank lines, including ones with only spaces, are skipped using strip() and length(), and no empty row reaches the later steps."
    - weight: 7
      description: "Step 2: Tokenizing each row"
      preemerging: "Rows are not split into tokens, or are split on the wrong delimiter."
      beginning: "Rows are split with split(\",\") but the values are used as Strings, or the wrong column index is used for some values."
      progressing: "Each row is split and the four measurements are converted with Double.parseDouble, but the species is mishandled in one case (for example, a wrong index or a comparison with ==)."
      proficient: "A commaSeparate function splits each line, the four measurements are converted with Double.parseDouble, the species stays a String compared with equals, and the README states the index of each column."
    - weight: 9
      description: "Step 2: Twelve arrays by species and column"
      preemerging: "No per-species arrays exist; all values are mixed together."
      beginning: "Some of the 12 arrays exist (sepal or petal only, or one species missing), or values land in the wrong array."
      progressing: "All 12 arrays exist and are filled by species and column, but with one swapped or missing column or a hard-coded size."
      proficient: "All 12 arrays (sepal length, sepal width, petal length and petal width, for each of setosa, versicolor and virginica) hold exactly the right values, sized by the data and not by a hard-coded count."
    - weight: 8
      description: "Step 3: Mean function and the 12 means"
      preemerging: "There is no mean function, or its result is wrong for a simple array."
      beginning: "A mean function exists but is wrong in some cases (for example, integer division or an off-by-one in the loop), or it is called only a few times."
      progressing: "A correct mean function is called on the 12 arrays, but with copy-pasted calls or one wrong array."
      proficient: "One correct mean function (sum divided by n) is called 12 times, in a loop over the arrays or an equivalent, and the 12 means are printed."
    - weight: 7
      description: "Step 4: Euclidean distance function"
      preemerging: "There is no distance function, or it does not take a square root of summed squares."
      beginning: "A distance function exists but uses the wrong formula, drops a feature, or takes the wrong parameters."
      progressing: "The distance function is correct for four features but is called with one wrong mean or argument order."
      proficient: "One function takes the unknown flower's four measurements and one species' four means and returns the Euclidean distance correctly, and it is reused for all three species."
    - weight: 8
      description: "Step 4: Classifying a new flower"
      preemerging: "The program never prints a classification."
      beginning: "Distances are printed for fewer than three species, or the prediction is not the smallest distance."
      progressing: "All three distances are printed and the smallest is chosen, but the flower values are hard-coded, or the choice fails on an edge case."
      proficient: "The unknown flower's values are read in, all three distances are printed, and the species with the smallest distance is printed as the prediction, correctly for flowers near each species."
    - weight: 4
      description: "Testing with several inputs"
      preemerging: "No evidence the program was run on more than one input."
      beginning: "One or two inputs were tried and the results are not described."
      progressing: "Several inputs were tried, including one near each species, but no result is written down."
      proficient: "Several inputs, including one near each species and a borderline flower, were tried, and the results are described in the README."
    - weight: 6
      description: "Written questions answered in the README"
      preemerging: "The questions on this page (paper averaging, functions, classes, column indexes) are not answered."
      beginning: "Fewer than half of the bolded and paper questions are answered, or answers are one word."
      progressing: "Nearly all questions are answered, with one missing or incorrect (for example, the average sepal length of the Virginica rows)."
      proficient: "Every bolded question and every paper question is answered correctly and in your own words."
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days after the due date, so most of the late penalty applies, or the deliverable had already closed."
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)."
      progressing: "Submitted 1 to 2 days after the due date (10 or 20 percent late penalty)."
      proficient: "Submitted by the due date, with the final version you meant to hand in."
    - weight: 3
      description: "Submission logistics"
      preemerging: "You submitted in the wrong place or in a format that cannot be opened (a ZIP export of your project from the IDE, with your README saved before exporting), or no submission can be found"
      beginning: "You submitted in the right place, but more than one thing is wrong, such as the wrong file type, several competing submissions, or a file that does not open"
      progressing: "You submitted as directed (a ZIP export of your project from the IDE, with your README saved before exporting) with one small slip, such as an extra duplicate submission or one file that needed a second try"
      proficient: "You submitted once, in the right place and format (a ZIP export of your project from the IDE, with your README saved before exporting), and everything opens without any trouble"
    - weight: 4
      description: "Code documentation"
      preemerging: "Almost no comments, and functions have no Javadoc comments."
      beginning: "Javadoc style comments appear on some functions only, or comments only repeat the code line by line."
      progressing: "Javadoc style comments appear on every function, but non-trivial steps inside functions are not explained."
      proficient: "Javadoc style comments appear on every function (purpose, parameters, return value), and comments explain each non-trivial step."
    - weight: 3
      description: "README documentation"
      preemerging: "The README is missing or blank."
      beginning: "The README exists but is thin: it does not say what the program does or how to use the program, including anything you type in."
      progressing: "The README describes what you did and how, and how to use the program, including anything you type in, with one gap such as a missing explanation of a function."
      proficient: "The README describes what you did, how you did it, and how to use the program, including anything you type in, so a classmate could run your program from the README alone."
    - weight: 3
      description: "All required files included"
      preemerging: "You left out most required items (the source code, the README, and the data/iris.data file the program reads)"
      beginning: "You left out two or more required items, or they will not open"
      progressing: "You left out one required item, or one does not open"
      proficient: "You included every required item, and each one opens: the source code, the README, and the data/iris.data file the program reads"
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "Your submission is mostly clutter: build output, compiled files, IDE or OS files, old copies, or other people's work"
      beginning: "You included several unneeded items, such as build or dist folders, class files, IDE settings, or duplicate copies of the project"
      progressing: "You included one or two small unneeded items, such as a single stray file or an old copy of one source file"
      proficient: "You included only the required items: no build output, compiled files, IDE or OS files, duplicate or old copies, or secrets"
    - weight: 3
      description: "Organization"
      preemerging: "Your files are scattered with no structure, and your code is hard to follow because of inconsistent indentation and spacing"
      beginning: "Your structure is partly there (source code in the project source folder and data in a data subdirectory), but your indentation or spacing is inconsistent in many places, or related items are in unrelated places"
      progressing: "Your structure follows the directions (source code in the project source folder and data in a data subdirectory) and your code is indented and spaced consistently, with a few isolated slips"
      proficient: "Your structure follows the directions (source code in the project source folder and data in a data subdirectory); the indentation, spacing and ordering of your code are consistent throughout"
    - weight: 3
      description: "Naming"
      preemerging: "Your names mostly ignore what the assignment specifies, and the rest are single letters or give no clue to their purpose"
      beginning: "Some of your required names are wrong or missing (function, variable and class names such as readCSV and commaSeparate), or the other names follow no consistent convention"
      progressing: "Your required names are exact, and your other names are descriptive and mostly consistent, with a few unclear ones"
      proficient: "Every one of your required names is exact (function, variable and class names such as readCSV and commaSeparate), and every other name is meaningful and follows one convention you chose, applied consistently, including your file names"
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
    - rtitle: "Strings Activity"
      rlink: "../Activities/Strings"
    - rtitle: "Arrays Activity"
      rlink: "../Activities/Arrays"    
    - rtitle: "ArrayList Activity"
      rlink: "../Activities/ArrayList"
    - rtitle: "Iteration Activity"
      rlink: "../Activities/Iteration/For"
    - rtitle: "File I/O"
      rlink: "../Activities/FileIO" 
    - rtitle: "Flower Classification Example"
      rlink: "../Activities/FlowerClassifier"
  questions:
    - "On paper, read the first four lines of the Iris CSV file where the flower is Setosa, where the flower is Virginica, and where the flower is Versicolor.  Still on paper, group the numbers into three separate lists, according to the flower species.  What is the average sepal length of the Virginica flowers?"
    - "What functions would you write to help you to solve this problem?"
    - "What classes do you suggest to organize your data?"
    
tags:
  - strings
  - arrays
  - iteration
  - math
  
---

The [Iris Flower Dataset](https://en.wikipedia.org/wiki/Iris_flower_data_set) is a classic dataset proposed by [R. A. Fisher](https://en.wikipedia.org/wiki/Ronald_Fisher) to demonstrate the use of the Fisher Linear Discriminant, which is a classic instrument to separate and classify data.  

In this assignment, you will read the classic Iris dataset, and use information obtained about different types of flowers to predict what kind of flower an unknown specimen is knowing only its measured data values.  

Here are examples of the three flowers, taken from the [Iris Flower Dataset Wikipedia page](https://en.wikipedia.org/wiki/Iris_flower_data_set):

| Setosa | Versicolor | Virginica |
|-|-|-|
| <a title="Radomil Binek / CC BY-SA (http://creativecommons.org/licenses/by-sa/3.0/)" href="https://commons.wikimedia.org/wiki/File:Iris_versicolor_3.jpg"><img width="150" alt="Iris versicolor 3" src="https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/Kosaciec_szczecinkowaty_Iris_setosa.jpg"></a> | <a title="No machine-readable author provided. Dlanglois assumed (based on copyright claims). / CC BY-SA (http://creativecommons.org/licenses/by-sa/3.0/)" href="https://commons.wikimedia.org/wiki/File:Iris_versicolor_3.jpg"><img width="150" alt="Iris versicolor 3" src="https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/Iris_versicolor_3.jpg"></a> | <a title="Frank Mayfield / CC BY-SA (https://creativecommons.org/licenses/by-sa/2.0)" href="https://commons.wikimedia.org/wiki/File:Iris_virginica.jpg"><img width="150" alt="Iris virginica" src="https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/Iris_virginica.jpg"></a> |

The dataset can be [downloaded](http://archive.ics.uci.edu/ml/datasets/Iris) and saved into your project directory.  On the [Iris download page](http://archive.ics.uci.edu/ml/datasets/Iris), click the `Data Folder` link, and then download the `iris.data` file.  The format of this file is a [Comma Separated Value (CSV)](https://en.wikipedia.org/wiki/Comma-separated_values) file, meaning that each token on a line is separated by a comma character (as opposed to spaces which we used earlier).  This particular CSV does not have a header, so even the first row of data is an actual data record.  The format of the file is as follows:

```
SepalLength,SepalWidth,PetalLength,PetalWidth,SpeciesClassification
```

The lengths and widths are numeric values, and the classification is either `setosa`, `versicolor`, or `virginica`.  Given the sepal and petal widths and lengths, we can make a prediction about new types of flowers whose classification is unknown to us.  Generally, the more examples we have of each type of flower, the more accurate our prediction will be.

Here is a sample of the data, taken from [http://archive.ics.uci.edu/ml/machine-learning-databases/iris/iris.data](http://archive.ics.uci.edu/ml/machine-learning-databases/iris/iris.data):

```
5.1,3.5,1.4,0.2,Iris-setosa
4.9,3.0,1.4,0.2,Iris-setosa
4.7,3.2,1.3,0.2,Iris-setosa
4.6,3.1,1.5,0.2,Iris-setosa
5.0,3.6,1.4,0.2,Iris-setosa
```

Before we begin, open the CSV file in your favorite spreadsheet program.  You'll see four numeric columns and a classification, as you saw above.  Plot any two of the numeric columns on a scatterplot graph.  **What do you notice?**  Here is an example of such a plot comparing the Sepal Width *vs* the Sepal Length, taken from [scikit-learn](https://scikit-learn.org/):

![Sepal Width vs Sepal Length Plot, with Flower Classifications Color Coded from scikit-learn](https://web.archive.org/web/20241124103558/https://scikit-learn.org/stable/_images/sphx_glr_plot_iris_dataset_002.png)

Notice that some points are clearly off to the left from the other two groups, while two groups are intermixed along the bottom right of the graph.  That's because the sepal width and sepal length does not perfectly separate our species of flowers into unique clusters.  If we add a third dimension to our graph by adding, say, the petal length (or even add more dimensions: arrays can have dimensions beyond what we can visualize!), we might be able to separate those points even further.  If the clusters of data are far apart, we can guess which cluster a new, unknown data point belongs to, by measuing how far it is from the center of each cluster and inferring that it belongs to the nearest center.  In this assignment, we will write a program to compute centroids of three species (virginica, versicolor, and setosa flowers) over four dimensions (sepal length, sepal width, petal length, and petal width), and compute the nearest of these three 4-D centroids to a flower whose species we do not know but whose petal and sepal length and width we can measure!

## Step 1: Reading the CSV File
Open the CSV file for reading.  Since it is a CSV file, a `Scanner` is a good choice, as we can read the text line-by-line.  Using the `split` function, you can obtain an array of values for each row.  This array will contain the sepal length, sepal width, petal length, petal width, and the known classification of that particular flower.  The `split` function accepts a `String` parameter representing the delimiter character on which to split.  For a CSV, that's the comma character.  Read the text file into an `ArrayList<String>`, in which each array element is a line from the file, and return that `ArrayList`.

[Download](http://archive.ics.uci.edu/ml/machine-learning-databases/iris/iris.data) and save the `iris.data` file into your project directory under a `data` subdirectory, and verify that you can read the CSV file, comma separate each line of the array you get back in a loop, and print the array values to the screen as a test.  The `filePath` that you pass to `readCSV` will be `"data/iris.data"`.  **Hint: you do not have to modify the `commaSeparate` or `readCSV` functions to do this, and you should not!  Rather, call each of these functions from `main()` instead.**

### Skipping Blank Lines

You might notice that a few lines at the end of the file are blank.  If you try to split this, you won't find any data, so this will cause some problems within your program.  So, if a line is blank, it is best to skip it.  Use the `String.strip()` function to remove any blank spaces from the line, and then use the `String.length()` function to ensure that there is at least one non-blank character on the line.  Use an `if` statement to only process lines whose lengths are greater than `0`.

## Step 2: Processing the Input and Separating Each Row of Values into Separate Arrays Based on their Species and Column
Now, you will use the `ArrayList` that you generated by reading the CSV file, comma-separate (or "tokenize") each line in a loop into an array of tokens; in the loop (but after you tokenize each line), you will gather the sepal length, sepal width, petal length, petal width, and species from the array of tokens.  

Additionally, recall that the `String.split()` function will separate a `String` into an array of individual `String` values separated by a delimiter parameter that you can provide.  Refer to the [Javadoc](https://docs.oracle.com/javase/7/docs/api/java/lang/String.html#split(java.lang.String)) for a refresher!

If the species is a `setosa` flower, store the petal length into an array made just for setosa flower petal lengths.  Similarly, use separate arrays for the `versicolor` and `virginica` flowers as well.  By the time you are finished reading the text file, you should have an array containing all the `setosa` petal lengths, one for all the `setosa` petal widths, and so on.  You will have created 12 arrays of `Double` values:

1. an array containing the sepal lengths of `Iris-setosa` flowers
2. an array containing the sepal lengths of `Iris-versicolor` flowers
3. an array containing the sepal lengths of `Iris-virginica` flowers
4. an array containing the sepal widths of `Iris-setosa` flowers
5. an array containing the sepal widths of `Iris-versicolor` flowers
6. an array containing the sepal widths of `Iris-virginica` flowers
7. an array containing the petal lengths of `Iris-setosa` flowers
8. an array containing the petal lengths of `Iris-versicolor` flowers
9. an array containing the petal lengths of `Iris-virginica` flowers
10. an array containing the petal widths of `Iris-setosa` flowers
11. an array containing the petal widths of `Iris-versicolor` flowers
12. an array containing the petal widths of `Iris-virginica` flowers

**Hint: you might optionally consider making an array of these 12 arrays when you first create them, so that you can call your mean function in a very simple loop (and avoid having to paste the function call 12 different times!).**

Each of these columns will always be in the same position, so to obtain the `SepalLength` value of a given line, it will always be the same index of the array returned by `commaSeparate`.  **Specifically, given the example file columns and values given above, what array index will contain the `SepalLength`, `SepalWidth`, `PetalLength`, `PetalWidth`, and `SpeciesClassification` from your "tokenized" array?**

Note that these arrays contain `Double` values, even though your tokens array is of `String`s.  You can convert each `String` (that contains text representing a number) to its true numeric value using the `Double.parseDouble()` function (example below).  Note that you should not convert textual (non-numeric) `String` values!  So, if a `String` contains the species, like `Iris-setosa`, that should be read into a `String` and not converted to a `Double`; rather, the lengths and widths should!

```java
// For example, if str contains "3.14", then val will be the Double 3.14
Double val = Double.parseDouble(str); 
```

In summary, loop over your array of lines and comma separate ("tokenize") each one in a loop.  In the same loop, decide what species of flower you have.  One of the values of your tokenized `line` array will contain the species (the same index each time!).  You can use the `String.equals()` method on the `tokens` array element corresponding to the flower species to determine if your species equals `Iris-setosa`, `Iris-versicolor`, or `Iris-virginica`.  Use an `if` statement to figure out which one!  Finally, put each of the four numeric values into each of four arrays corresponding to its value (the sepal length, sepal width, petal length, or petal width).  As a reminder, you will know which value is which because they'll always be in the same order, and so they will have the same array index each time.  For example, the sepal length will always be index `[0]`.  Your `if` statement will show you which of the three sets of 4 arrays you're inserting into during this iteration of the loop (the set corresponding to the setosa flower, the virginica flower, or the versicolor flower).  

## Step 3: Obtaining the Features: the Mean of the Sepal and Petal Length and Width of Each Species
Write a function that computes the mean of an array of `double` values or an `ArrayList<Double>` (whichever would be more convenient for you!).  Use this function to compute the mean of these arrays.  The formula for the mean is provided for your convenience:

Mean (<span>\\(\mu\\)</span>): <span>\\(\mu = \frac{\sum\limits_{i=1}^{n} x_{i}}{n}\\)</span><br>

When you have finished, you should have called this function 12 times on 12 different arrays, and obtained the mean of each of the 12 arrays you created in Step 2.

## Step 4: Classifying a New Flower
Using the means you just computed, which we call our data features, we will try to determine the classification of an unknown flower, by comparing it to the examples we've just learned!

Make up values for a flower (any values you like!) based on the data that you see in the Iris data set.  Try to choose values that you know should align with one classification of flower over the others (that is, choose values close to the bunch of values for a particular type of flower); this way, you can check your work.  To classify our unknown flower, we will consider the means of our four original columns, separated into each of the three species: the sepal lengths, sepal widths, petal lengths, and petal widths as points in 4-dimensional space (one dimension for each of the four columns).  Your unknown flower is also a point in 4-D space, and it is going to be closer to one of those mean points than it is to the others.  I will call these points "centroids" - the center of the mean of the sepal length, sepal width, petal lenth, and petal width for a particular species.  The centroid with the smallest distance to our unknown flower is going to be our prediction.  From geometry, you may recall the Euclidean Distance as a measure of precisely this distance.  Here is the formula:

Euclidean Distance: <span>\\(d = \sqrt{(x_{petalLength}-\mu_{petalLength})^{2} + (x_{petalWidth}-\mu_{petalWidth})^{2} + (x_{sepalLength}-\mu_{sepalLength})^{2} + (x_{sepalWidth}-\mu_{sepalWidth})^{2}}\\)</span>

Where <span>\\(\mu\\)</span> represents one of the means of a particular feature (such as the `petalWidth`) for a particular flower (such as the `versicolor`) that you computed in Step 3.  

Because you will be computing several of these distance measurements, begin by writing a function that computes the Euclidean Distance.  This function will accept your unknown flower `sepalLength`, `sepalWidth`, `petalLength`, and `petalWidth`, as well as the mean of one species' `sepalLength`, `sepalWidth`, `petalLength`, and `petalWidth` that you computed in Step 3.  **Hint: you don't have to pass all 12 means here!  We will call this function three times, each time passing it four of the means corresponding to one of the species (for example, just the four virginica means, or just the four setosa means).  That's because we will compare the three Euclidean Distances (virginica, setosa, versicolor) that we get for our unknown flower, and predict that our unknown flower species is the one with the smallest of the three Euclidean Distances!**

You will compute three of these Euclidean Distances: one using the means of the `setosa` flower, one using the means of the `versicolor` flower, and one using the means of the `virginica` flower.  `x` is your made up flower that you're looking to classify.  So, for the first Euclidean Distance, when you consider the `setosa` flower, you should compute <span>\\(\mu_{petalLength}\\)</span>, <span>\\(\mu_{petalWidth}\\)</span>, <span>\\(\mu_{sepalLength}\\)</span>, and <span>\\(\mu_{sepalWidth}\\)</span> as the means of those columns, but only for those rows that correspond to a `setosa` classification in the input data set.  By doing this, we are "teaching" our algorithm about what a `setosa` flower "looks like" according to these data features.  This is called "training" the algorithm.  If we provide enough examples, and as long as the features that we compute from those examples (like the mean) differentiate one flower from another, we'll be able to predict unknown flowers based on its own features by comparing them to the training features we're computing now.  In this case, that comparison is being made using the Euclidean Distance, which tells us how "close" or "far" an unknown flower is from the training features (in this case, the means) we observed.

Print out all three of your Euclidean Distances (one distance from your unknown flower to the centroid of the setosa flowers, one to the centroid of the versicolor flowers, and one to the centroid of the virginica flowers), and choose the flower corresponding to the smallest Euclidean Distance you calculated.  That is your prediction.  Read in values for the petal and sepal lengths and widths (as `double` values) from the user via the keyboard for a made up flower, and make the prediction!

## Extra Credit (15 Points): Experimenting with the Data

### Classifying the Input Samples
Iterate a second time over each line of the Iris Dataset CSV file (or over the `ArrayList<String>` that you generated by reading it the first time, if you still have that variable!).  This time, pretend that you do not know the classification, and use those values as your "made up flower" to be classified.  In your program, compare your classification to the actual classification from the CSV, and print out your accuracy rate.

### Studying the Effect of More or Fewer Samples
**What happens if you only read 10, 5, or 1 example of a `setosa` flower?**  Modify your program to read only the first N rows of each of the flower types.  **How well are you able to predict your flowers?**  Use the accuracy rate you computed above, and graph your accuracy over N=1, 5, 10, and the whole dataset.

### Fisher Linear Discriminant
It is usually the case that adding more rows to our input data results in better classification (at least to a plateau).  However, it's not always the case that adding more columns ("features") to the dataset makes for better prediction.  If we use too many columns, our accuracy actually starts to decrease.  **If we needed to remove some columns, how would we choose which columns to keep and which to remove?**  Let's find out which column(s) are helping us classify the data the best.  We can do this by computing the Fisher Linear Discriminant (developed by Fisher, who also provided this classic Iris dataset).  

The key idea behind Fisher's Linear Discriminant is that data can be separated into classes if those classes have a relatively small variance, and the data between the classes have a relatively high variance.  The variance is the average squared difference from the mean of a collection of data (we use the square of the difference so that the difference is always positive).  It is computed as follows, and you should write a function to compute the variance of an array of data (note that the variance function uses the array mean, but you should already have a function to compute the mean of an array!):

Variance (<span>\\(\sigma^{2}\\)</span>): <span>\\(\sigma^{2} = \frac{\sum\limits_{i=1}^{n} ((x_{i}-\mu)^{2})}{n}\\)</span>

Imagine two different coins (for example, an American quarter and an American dime).  The quarter has a large radius and weight compared to the dime.  If you looked at enough quarters and dimes, each one might have a slightly different radius and weight because of wear and tear, but generally, they would be close together, but the radius and weight of each dime would differ greatly from those of the quarter.  It is important to compute features that do not overlap between classifications.  For our flower example here, our classification worked out because the petal and sepal lengths/widths were generally far apart between the different types of flowers (but also close together for each type of flower).  As a result, comparing unknown flowers to the means of these features provided a reasonable prediction of the flower type.  The Fisher LDA function gives us a mechanism to measure this feature "closeness" formally.

As you will learn in statistics, and implemented above in this assignment, the variance is a measure of the difference of the data elements to their overall mean.  Therefore, Fisher's idea can be expressed mathematically: 

<span>\\(FisherLDA \propto \frac{(\mu_{1} - \mu_{2})^{2}}{\sigma_{1}^{2} + \sigma_{2}^{2}}\\)</span>

Recall that the mean is represented by (<span>\\(\mu\\)</span>), and the variance is represented by (<span>\\(\sigma^{2}\\)</span>).

The FisherLDA is large when the numerator is large and the denominator is small.  That is, when the difference of the means is large, and the sum of the variances is small.  This occurs when the means of the two classes differ greatly (like the dime and the quarter), while the variance of each is relatively small.

The Linear Discriminant function tells us how separable a feature is into two classes, and it only requires the mean and variance, which we have!  For each feature (the original arrays of the lengths/widths from the data set that you created in Step 2), compute the Linear Discriminant function for the following features:

1. The `setosa` sepal length *vs* the `versicolor` sepal length
2. The `setosa` sepal length *vs* the `virginicia` sepal length
3. The `versicolor` sepal length *vs* the `virginicia` sepal length
4. The `setosa` sepal width *vs* the `versicolor` sepal width
5. The `setosa` sepal width *vs* the `virginicia` sepal width
6. The `versicolor` sepal width *vs* the `virginicia` sepal width
7. The `setosa` petal length *vs* the `versicolor` petal length 
8. The `setosa` petal length *vs* the `virginicia` petal length 
9. The `versicolor` petal length *vs* the `virginicia` petal length 
10. The `setosa` petal width *vs* the `versicolor` petal width
11. The `setosa` petal width *vs* the `virginicia` petal width 
12. The `versicolor` petal width *vs* the `virginicia` petal width

At first glance, this seems like a lot of work!  Before you start writing code, remember that you can do this once, but implement the code in a function that accepts the two arrays as parameters.  Then, just call the functions with the right pair of arrays, and you're done!

Here are a few questions to consider about the data:

- **Which column/feature (i.e., the "sepal length") best separates the `setosa` and the `versicolor` flowers?**
- **Which column best separates the `setosa` and the `virginica` flowers?  Which column seems the best overall?**  
- **Do any columns appear to do a poor job separating any of the classes?**  
- **Which columns would you use for our approach?**  
- **Based on your findings, which two flowers do you think are most easily distinguished between each other, and why?**

Finally, remove the columns you selected based on the Linear Fisher Discriminant, and plot your new classification accuracies for N=1, 5, 10, and the whole dataset like you did in that part.  **Did you sacrifice any classification accuracy (and how much, if so) by removing one or more columns with relatively low LDA score?**

## What to Turn In

1. Upload one exported NetBeans project ZIP, once, on the Canvas submission page for this assignment. This page does not set file names, so name your files clearly and use the same convention throughout.
2. Inside the ZIP: your Java source files (including the `readCSV` function) and the data file at `data/iris.data`.
3. A `README`, saved before you export, that answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Leave out compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!**

## Ethical Use of Learning Algorithms

### Avoiding Discrimination

Generalizing features to a mean has the potential to bias an algorithm, either unintentionally or intentionally, toward making decisions that disadvantage people.  This is known as [Algorithmic Bias](https://en.wikipedia.org/wiki/Algorithmic_bias).  This [case study](../files/lab-ethics/An algorithm discriminates.pdf)  \[[^1]\] describes a common scenario in which [Principal Component Analysis (PCA)](https://en.wikipedia.org/wiki/Principal_component_analysis) is applied to a dataset to determine which features best separate the data.  PCA is another technique for selecting the best subset of column features to use in a learning algorithm (like we did here with the Fisher LDA score).  In this example, the PCA algorithm was used to select features that are discriminatory.  **What steps can developers take to ensure that they are equitible when classifying data?**  **In particular, what can be done to avoid developing algorithms that discriminate according to implicit bias or "blind spots?"**

[^1]: Jason Ludwig, Kendall Darfler, Kristene Unsworth, and Kelly Joyce.  "An Algorithm Discriminates." Online Ethics Center for Engineering, 11/28/2017. 

### Publication in the Annals of Eugenics

Like other seminal statistical tools of the day (for example, the [Student t-test](https://onlinelibrary.wiley.com/doi/epdf/10.1111/j.1469-1809.1939.tb02192.x)), Fisher's work was [published](https://onlinelibrary.wiley.com/doi/abs/10.1111/j.1469-1809.1936.tb02137.x) in the Annals of Eugenics in 1936.  Wiley Publishing includes a foreword to these articles as follows:

> The articles published by the Annals of Eugenics (1925–1954) 
> have been made available online as an historical archive intended 
> for scholarly use. The work of eugenicists was often pervaded by 
> prejudice against racial, ethnic and disabled groups. The online 
> publication of this material for scholarly research purposes is 
> not an endorsement of those views nor a promotion of eugenics in 
> any way.

I endorse and echo this sentiment.  We use these statistical techniques ubiquitously throughout science, mathematics, engineering, and computation.  That ubiquity has the potential to obfuscate potentially harmful context and applications.  We will discuss this in more detail in class, but for now, let us commit to applying these valuable techniques in contexts that do no harm.  To do this successfully requires more than a mere avoidance of overt bigotry; rather, we must be mindful of implicit bias, microaggressions, and the potential for generalized and algorithmic analysis to amplify systemic bias, both implicit and overt.
