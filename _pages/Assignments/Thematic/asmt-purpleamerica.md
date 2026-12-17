---
layout: assignment
permalink: /Assignments/PurpleAmerica
title: "CS173: Intro to Computer Science - Purple America"


info:
  coursenum: CS173
  points: 100
  goals:
    - To manipulate String variables in common ways using practical data found on the web for a meaningful purpose.
    - To use iteration to facilitate the rendering of many counties in a graphical display
    - To use the HashMap data structure for storing associated key-value pairs
    - To use the ArrayList data structure as a generic container
    - To utilize library functionality from external jar files and build upon existing functionality
  rubric:
    - weight: 8
      description: "Part 1: Read the GPS coordinates file and its header (minX, minY, maxX, maxY, region count)"
      preemerging: "The file is not read, or the program crashes on the file"
      beginning: "The file is read, but the header values are missing or wrong"
      progressing: "The header values are read and stored, with one wrong or hard-coded"
      proficient: "The file is read with the readFile function, and the top-left and bottom-right values and region count are stored as minX, minY, maxX, maxY and the count"
    - weight: 14
      description: "Part 1: Parse each region into a HashMap (RegionName and Coordinates with x and y arrays)"
      preemerging: "No regions are parsed, or the data is not stored in a HashMap"
      beginning: "Some regions are parsed, but names, states or coordinates are lost or misaligned"
      progressing: "All regions are parsed with names and x and y arrays, but with a problem such as extra spaces left in values or a wrong key"
      proficient: "Every region is parsed using split, strip and Double.parseDouble, stopping at each blank line, and stored in a HashMap with the region name and a Coordinates HashMap holding the x and y lists"
    - weight: 10
      description: "Part 2: Scale latitude and longitude to the [0, 1] plane"
      preemerging: "Coordinates are not scaled, so nothing appears in the window"
      beginning: "The formula is attempted but wrong, so the map is clipped or flipped"
      progressing: "Scaling uses the minimum and maximum values but one axis is off"
      proficient: "Each x and y is scaled with (value - min) / (max - min) using the header values, so the map fits the window"
    - weight: 10
      description: "Part 2: A function that draws one region as a filled polygon"
      preemerging: "No drawing function, or it does not draw"
      beginning: "A function exists but only works for a fixed array or a single region"
      progressing: "The function takes an ArrayList of Doubles and draws a region, with a minor problem"
      proficient: "A function (such as drawRegion) takes the x and y ArrayLists, converts them for StdDraw.filledPolygon, and draws any one region"
    - weight: 8
      description: "Part 2: Iterate over every county in the HashMap to draw the map"
      preemerging: "No loop, or only one county appears"
      beginning: "Several counties are drawn, but many are missing"
      progressing: "Nearly all counties are drawn, with a small gap or repeat"
      proficient: "A loop visits every region in the HashMap and draws every county on the map"
    - weight: 8
      description: "Part 3: Read the election results file for each state"
      preemerging: "No election file is read"
      beginning: "The file is read for a fixed state only"
      progressing: "The correct file is opened per state but the CSV parsing has a problem"
      proficient: "The state abbreviation from the region data builds the file name (such as PA2008), and the comma-separated lines are read and matched to each county"
    - weight: 8
      description: "Part 3: Compute red, green and blue from each candidate's share of the votes"
      preemerging: "Colors are fixed or not computed"
      beginning: "The ratio is attempted but wrong, for example integer division gives 0 or 255 everywhere"
      progressing: "The shares are correct but not scaled or converted to int 0 to 255 correctly"
      proficient: "Each color is the candidate's votes divided by the total votes, multiplied by 255 and converted to an int, with no integer-division error"
    - weight: 6
      description: "Part 3: Render the margin-of-victory map for an election of your choice"
      preemerging: "No colored map is displayed"
      beginning: "A map appears but is a single color or not the election chosen"
      progressing: "A shaded map appears with a few counties incorrectly colored"
      proficient: "A complete purple-shaded map appears for the election you chose, and you name which election in the README"
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days late, or not submitted"
      beginning: "Submitted 3 to 5 days late"
      progressing: "Submitted 1 to 2 days late"
      proficient: "Submitted by the due date (late work loses 10% per day, closes after 10 days, and nothing is accepted in finals week)"
    - weight: 4
      description: "Submission logistics"
      preemerging: "You submitted in the wrong place or format, or your ZIP does not open or import into NetBeans"
      beginning: "You submitted in the right place, but with more than one version, a broken link, or a project that needs fixing before it runs"
      progressing: "You submitted once as one ZIP exported from NetBeans, with one small logistics problem such as a missing name"
      proficient: "You submitted once, in the place the page names, as a single exported ZIP that opens and imports cleanly"
    - weight: 6
      description: "Documentation (README and comments)"
      preemerging: "No README, or a blank one, and few or no comments"
      beginning: "A README is present but does not say how to run the program or answer the bolded questions; comments are sparse"
      progressing: "A README describes what you did and how to use the program and answers most bolded questions; javadoc comments cover most methods"
      proficient: "A README explains what you did, how you did it, how to run and use the program, what each helper function does, and answers every bolded question; every method has a javadoc comment and non-obvious lines are commented"
    - weight: 4
      description: "All required files included"
      preemerging: "You left out several required files, or your project does not open"
      beginning: "You left out one or two required files, such as the README or a source file"
      progressing: "You included every source file, and the README or one supporting file has a minor omission"
      proficient: "You included every required file, and each one opens: the source files, any data files the program reads, and the README"
    - weight: 3
      description: "Nothing extraneous included"
      preemerging: "Many unneeded items: compiled output, IDE or OS files, or old copies of the project"
      beginning: "Several unneeded items, such as build or dist folders or backup copies"
      progressing: "One or two stray files, such as a .DS_Store or an unused file"
      proficient: "Only the project source, needed data files and the README; no build output, IDE or OS junk, or duplicate copies"
    - weight: 3
      description: "Organization and formatting"
      preemerging: "Your indentation and spacing are inconsistent throughout, and the project layout is hard to follow"
      beginning: "Your indentation and spacing are mostly appropriate but inconsistent in places, or your code is in an illogical order"
      progressing: "Your indentation, spacing and layout are consistent, with minor adjustments needed"
      proficient: "Your indentation, spacing and blank lines are consistent, your code follows a logical order, and your project folders are clear"
    - weight: 4
      description: "Naming and Style Guide"
      preemerging: "Your names mostly ignore what the assignment specifies, and the rest are single letters or give no clue to their purpose"
      beginning: "Some of your required names are wrong or missing (the file, class and method names the assignment gives, such as readFile), or the other names follow no consistent convention"
      progressing: "Your required names are exact, and your other names are descriptive and mostly consistent, with a few unclear ones"
      proficient: "Every one of your required names is exact (the file, class and method names the assignment gives, such as readFile), and every other name is meaningful and follows one convention you chose, applied consistently, including your file names"
  readings:
    - rtitle: "Iteration with the while Loop"
      rlink: "../Activities/Iteration/While"
    - rtitle: "Iteration with the for Loop"
      rlink: "../Activities/Iteration/For"
    - rtitle: "Strings Activity"
      rlink: "../Activities/Strings"
    - rtitle: "Conditionals Activity"
      rlink: "../Activities/Conditionals"
    - rtitle: "HashMaps Activity"
      rlink: "../Activities/HashMaps"
      
tags:
  - graphics
  - iteration
  - strings
  - hashing
  - numeric
  
---

In the United States, many elections, including the presidential election, are decided by a "winner-take-all" system via a "first-past-the-post" model.  In this model, people in a region cast votes for their candidate of choice among a set of candidates.  Whichever candidate receives the plurality of votes cast "wins" the election.  In American presidential elections, winning a particular region results in receiving a number of "Electoral College" votes; in many states, all of the electoral college votes are cast for the candidate who won the "first-past-the-post" vote in that state.

This results in an electoral map like the one below from the 2008 United States presidential election, in which information is lost pertaining to the margin of victory.  For example, it is known that President Obama won the Commonwealth of Pennsylvania in 2008 (due to the blue color), receiving its 21 electoral college votes; similarly, it is known that Senator McCain won the state of Texas (due to the red color) and received its 34 electoral college votes.  It is not known from this visualization, however, whether these states were won by a single vote or by a landslide.  For this reason, it is important to carefully choose visualizations that convey as much information as possible, and to be clear about the limitations of the visualization.

![2008 Presidential Election Electoral College Votes from Wikipedia](https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/ElectoralCollege2008.svg

A gradient can be seen when the margin of victory is depicted on a similar map through the use of color shading, as in the figure below (from [270towin.com](http://270towin.com)).  Whereas the map above draws each region in either red or blue to indicate the winner, Vanderplei renders the map with a mixture of colors to indicate the proportion of votes received for each candidate in that region.  

![2008 Presidental Election Electoral College Votes with Margin of Victory Shading from 270towin](https://www.270towin.com/historical-presidential-elections/timeline/margin-of-victory/maps/2008_mov.png)

Robert Vanderplei proposed a [Purple America](https://en.wikipedia.org/wiki/Purple_America) map that visualizes the margin of victory with a gradient of colors.  In the example below, he draws each region at a county-by-county level instead of a state-by-state level, to depict a more granular gradient.

![County by County Election Results on a Purple America Map from Wikipedia](https://commons.wikimedia.org/w/index.php?title=Special:Redirect/file/ElectionMapPurpleCounty.png)

Kevin Wayne \[[^1]\] developed a [SIGCSE Nifty Assignment](http://nifty.stanford.edu/2014/wayne-purple-america/purple-america.html) in which you will draw this map using GPS coordinates for the regions (states or counties), and then color code those regions using electoral results.  The GPS coordinates of each region and the electoral results in those regions will be given to you.

[^1]: Nick Parlante, Julie Zelenski, Josh Hug, John Nicholson, John DeNero, Antti Laaksonen, Arto Vihavainen, Frank McCown, and Kevin Wayne. 2014. Nifty assignments. In Proceedings of the 45th ACM technical symposium on Computer science education (SIGCSE ’14). Association for Computing Machinery, New York, NY, USA, 621–622. DOI:[https://doi.org/10.1145/2538862.2538995](https://doi.org/10.1145/2538862.2538995)

## Background: Drawing Figures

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

### Basic Drawing Functionality
You can draw arcs and circles using the following methods, once you add the jar to your project, by calling one of these functions from your program:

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

## Part 1: Reading GPS Coordinates for the Polygons

### Reading the GPS Coordinates File

Now we can read the GPS coordinates of the regions to be drawn.  Each region is a polygon specified by a set of latitude and longitude coordinates.  Our goal is to read this file, and create an array of X and Y coordinates from these GPS values to be rendered as polygons by the drawing library we used above.  We can pick any color for now to draw these polygons; we'll specify individual colors for each one later.

A set of GPS coordinates for each county in the United States can be found [here](http://nifty.stanford.edu/2014/wayne-purple-america/data/USA-county.txt).  You can use the `readFile` function below to read a file into an ArrayList of String values (one entry for each line in the file), so that we can parse the entries in this file.

```java
    // import the following at the top and remove the comments:
    // import java.io.BufferedReader;
    // import java.io.FileReader;
    // import java.util.ArrayList;
    // import java.io.IOException;
    
    /**
     * Read a text file, line by line, into an array of Strings
     * Adapted from https://www.journaldev.com/709/java-read-file-line-by-line
     * @param filePath the full or relative path to the file to be read
     * @param contents an array of Strings, to be populated with for each line read in the file
     * @return the contents parameter, which now contains an array of strings corresponding to the lines read from the file
     * @throws IOException if the file cannot be read (i.e., if it does not exist, or if the user does not have the required permissions to read the file)
     */
    public static String[] readFile(String filePath) throws IOException {
        ArrayList<String> contents = new ArrayList<String>();
        
        /* https://www.journaldev.com/709/java-read-file-line-by-line */
        BufferedReader reader;
        FileReader fileReader;
       
        fileReader = new FileReader(filePath);
        reader = new BufferedReader(fileReader);
            
        String line = reader.readLine();
            
        while(line != null) {
            contents.add(line);
            line = reader.readLine();
        }
        
        reader.close();
        
        String[] result = new String[contents.size()];
        result = contents.toArray(result);
        return result;
    }
```    

Download the [county coordinates file](http://nifty.stanford.edu/2014/wayne-purple-america/data/USA-county.txt) and save it in your project directory.   I created a subdirectory called `data` in my project directory and saved it there.  Use the `readFile` function to read this file (the path to this file is `./data/USA-county.txt` if you used a subdirectory called `data` like I did). 

The file is formatted as follows:

#### File Header
The first three lines of the file are the coordinates of the top left and bottom right used on the map, followed by the number of regions in the file.  Notice that Latitude and Longitude are separated by three spaces.
```
Latitude   Longitude
Latitude   Longitude
Count of the Number of Regions
<blank line>
```

####  Region
Each region is then displayed using the same format:

```
Region Name
State Abbreviation
Count of the Number of Polygon Latitude/Longitude corners`
 Latitude   Longitude
 Latitude   Longitude
 Latitude   Longitude
 ...
 Latitude   Longitude
 <blank line> 
```

The region name (for example, the name of the county) is followed by the state name (for example, PA for Pennsylvania), followed by the number of coordinates.  Like before, Latitude and Longitude are separated by three spaces, but there is also a space at the beginning of each Latitude/Longitude line.  

### Parsing the Region File
Loop through the array, reading each line of text, and generate two arrays of doubles for each region.  These arrays (x and y) will contain the latitude/longitude coordinates of the polygon defined by each region in the file.  Every time you read a new region (from the start of the region all the way to a blank line indicating the end of the region), create a `HashMap` to store the values for that region.  The `HashMap` should map a `String` (the region name) to a `HashMap<String, Double[]>` to contain the coordinates:

- RegionName: a String containing the name of the region
- Coordinates: another HashMap containing the GPS latitude and longitude coordinates

The Coordinates `HashMap` should map a `String` to a `Double[]` or an `ArrayList<Double>`, containining the following keys:

- x: an array of `Double` values containing the array of x coordinates of the polygon
- y: an array of `Double` values containing the array of y coordinates of the polygon

Note that you will need to remove the extra spaces within the Strings that you read, and "tokenize" the Latitude and Longitude values from each line (since both coordinates appear on each line of text).  The following functions will help you do this:

- `String.split(String delimiter)`: return an array of Strings, with one entry for word or "token" on the input String object on which split is called, where each word is separated by a "delimiter" given in the method parameter (note that our coordinate sare separated or delimited by three spaces)
- `String.strip()`: return a new string that is the original string being called upon but with any leading or trailing whitespace removed
- `String.length()`: Return an integer for the length of a string

<details>
  <summary>How would you know if you have reached a newline in the file, and are thus finished reading a region?  (Click to reveal)</summary>
  
  Each region is separated by a newline.  After removing whitespace from the line, the length of a blank line will be 0.  You can use the `String.strip()` method to remove leading and trailing whitespace from a string, for example: `line = line.strip();`.
</details>

Then, you will need to convert the Latitude/Longitude coordinates from a String to a double.  The standard library function `Double.parseDouble()` will do this for you, by taking a String parameter and returning its numeric value as a `double`.

## Part 2: Scaling the Coordinates to a Graphical Plane

### Converting the Latitude / Longitude Values to a [0, 1] Coordinate Plane
If you know the largest and smallest X,Y values from the whole file (hint: you do!), you can call these `maxX` and `maxY`, and compute the relative position on a [0,1] coordinate plane.

<details>
  <summary>How would you convert between absolute coordinates and a relative [0, 1] scale?  (Click to reveal)</summary>
  
  Each position is the relative distance on the X or Y axis as a ratio to the absolute distance represented on the original map.  So, a point (25, 50) on a [0, 100] coordinate scale would be 25% of the way across, and 50% of the way down that map.  This is obtained by dividing the coordinate value by the range on that axis (here, 100).  To account for negative coordinates (which can happen when using GPS coordinates!), we first subtract the minimum X and Y value on the map before computing this ratio.  The resulting value can be multiplied by the new range, but since we are using a [0, 1] projection, the new scale is 1, and there is no need to scale back up.  The formulae to scale GPS coordinates to a [0, 1] X/Y map are as follows:
  
  <br>
  <span>\(y = \frac{y - minY}{maxY - minY}\)</span><br>
  <span>\(x = \frac{x - minX}{maxX - minX}\)</span>
  
</details>

### Drawing a Custom Polygon using an Array of Coordinates
Earlier, we drew circles and rectangles on the screen using x and y coordinates.  We can also draw custom polygons by providing the x and y coordinate of each corner (that is, where to draw each line of the polygon).  We can specify all the x and all the y coordinates at once using an array, which combines all the x and y points into a single variable.  Here is an example that you can try:

```java
// Assumption: the edu.princeton.cs.algs4 package is imported in this file with
// import edu.princeton.cs.algs4.*;
// import java.awt.Color;

//... then you can do this:

// This is the RGB color of the polygon
int red = 0;
int green = 0;
int blue = 0;

/* x and y is an array of coordinates of the corners of the polygon - 
the polygon will be automatically closed by connecting the last point 
to the first point.  Here, the points are 
(0, 0), (0.2, 0), (0.2, 0.2), (0, 0.2), 
and, finally, back to (0, 0) automatically.
You will replace this with your own arrays.
Do not copy these x and y arrays - you'll use paramters instead! */
double[] x = {0, .2, .2, 0 };
double[] y = {0,  0, .2, .2};
    
Color color = new Color(red, green, blue);
   
StdDraw.setPenRadius(); // This resets the pen thickness to the default
StdDraw.setPenColor(color); 
StdDraw.filledPolygon(x, y); 
``` 

`StdDraw.filledPolygon` takes in an array of doubles (`double[]`).  If you are using an `ArrayList<Double>`, you can convert it to a `double[]` by pasting and calling this function into your program:

```java
// call this with:
// double[] xArr = toArray(x);
// where x is an ArrayList<Double>
// and you can pass x to filledPolygon (repeat for y!)
public static double[] toArray(ArrayList<Double> arr) { 
        // Make an array big enough to hold everything in the ArrayList
        double[] result = new double[arr.size()];
        
        // now copy each value!
        for(int i = 0; i < arr.size(); i++) {
            result[i] = arr.get(i);
        }
        
        return result;
}
```

### What to Do

When you parse your coordinate file, notice that the minimum and maximum latitude and longitude coordinates are given at the top of the file.  Read them prior to your loop and store them as your `minX`, `minY`, `maxX`, and `maxY` values.  

Now that you have an array of x and y coordinates scaled from 0 to 1, you can draw on the screen using these polygons!  Pass the arrays to `filledPolygon` using the code snippet above (replacing the array we gave you) to draw each region in the country.  Better yet, you can make a function to do this, so that you can pass the array for each region and draw them one by one!  Write a function that takes an `ArrayList<Double>` and draws the polygon using the above code snippet.  Let's call it `drawRegion(ArrayList<Double> x, ArrayList<Double> y)`

Then, in a loop, iterate over your `HashMap` set of counties to obtain the coordinates, and scale them to a 0 to 1 plane using the math formulas to scale according to the minimum and maximum x and y in the file (see above!).  Create new ArrayLists for the scaled values, or modify the values directly in your `x` and `y` arrays.  Pass the scaled `x` and `y` `ArrayList`s to the `drawRegion` polygon drawing function you wrote just above.  Try passing these newly scaled x and y coordinate arrays to your polygon drawing function; they should now render (albeit in a single color).

## Part 3: Generating Color Codes from Electoral Votes

### Reading the Electoral Votes File and Generating the Color Codes
Coordinate data for other geographic regions (for example, a state-by-state map of the United States, or a map of each state by county) can be found [here](http://nifty.stanford.edu/2014/wayne-purple-america/purple-america-data.zip).  In addition, this file contains the election results for a given year (for example, USA1968.txt for the state-by-state presidential election in 1968, or PA2008.txt for the county-by-county presidential election results in Pennsylvania in 2008).  The format of this file is a [Comma Separated Value (CSV)](https://en.wikipedia.org/wiki/Comma-separated_values) file, meaning that each token on a line is separated by a comma character (as opposed to spaces which we used earlier).  The first line is a header line, giving the labels for each column in the file (for example, the name of each candidate).  This can be ignored; each subsequent line contains:

```
State Name,Candidate 1 Votes,Candidate 2 Votes,Candidate 3 Votes
```

If you are drawing each county, you'll need to open up the file named as the abbreviated state followed by the election year you're interested in.  For example, Alabama in 2004 would be AL2004.txt.  Fortunately, you will know the abbreviated state name: recall that it is included in the GPS file you read earlier, and you saved it in the `HashMap` you created!  If you loop over each of these HashMaps, you can open the correct file given the abbreviated state name, and then read the election results file using a similar approach to the one you took when reading the GPS coordinates file.  This time, the tokens are delimited by commas instead of spaces.

When you define the color of each county region earlier, compute the red, green, and blue ratios based on the following formula:

<span>\\(colorConcentration_{c = candidate} = \frac{votes_{c}}{\sum_{i \in candidates} votes_{i}}\\)</span>

That is, the concentration of a color is the ratio of total votes received by the candidate represented by that color.  Multiply that ratio by 255 and convert to an integer, and you have the RGB entry for that region.  Repeat this for red, green, and blue (one color for each candidate), and you have a complete color definition for that region!  In our `filledPolygon` code example above, where are the red, green, and blue color values set?  Make the colors parameters to your function to draw a polygon, and specify them using the red, green, and blue `colorConcentration` values you just computed!  Each region should now render on your screen using a color that blends the votes cast for each candidate from that region.

Render the map using margin-of-victory color shading for the election of your choice.

## Extra Credit (10 Points Each)

### Extra Credit 1: Only Read the File Once: Using a Cache for Better Performance
You may have noticed that it was necessary to open and read each election results file more than once (for example, once for every county you encounter).  You can avoid this by storing the electoral file in memory every time you read it.  This is known as creating a "cache" and will allow your program to run much faster, since disk I/O operations are much slower than other computations.

<details>
  <summary>How might a dictionary allow you to check if a file has been read yet, and then to read it if necessary?   (Click to reveal)</summary>
  
  The state or filename could be the dictionary "key;" if the key is not present in the dictionary, then the file has not yet been read.  Once the data has been read from the file, it can be inserted into the dictionary under that key.  Next time the file is needed, the key will be present in the dictionary, and the data can be accessed without re-reading the file.  In other words, the file must be read only if the data is not in the dictionary.  After reading the file (once), the data is stored in the dictionary for subsequent use.
  
</details>

### Extra Credit 2: Rendering a Different Map
Create or read a map GPS coordinates for another region, and render it.  Think of another gradient visualization you can perform.  As long as you store your data in the same way as we did for this assignment, this program can be re-used for other visualizations without much if any additional effort!

### Extra Credit 3: Rendering with a Mercatur Projection
You may have noticed that the map of the United States appears somewhat distorted because it is projected on a square map.  Lines of latitude and longitude are rounded due to the curvature of the Earth.  Two-dimensional renderings often use a projection to distort the map in order to better render this curved surface on a rectangular 2D projection.  One such projection is a [Mercatur Projection](https://en.wikipedia.org/wiki/Mercator_projection).  Such projections must move the projection inaccuracies somewhere (since we are projecting a 3D surface onto a 2D one, some information must necessarily be lost somewhere!).  Mercatur projections exaggerate features at the extremes of the projection (that is, the top and bottom).  This is why Alaska and Greenland appear larger than they really are when projected in this way.  Howeve,r this better depicts the curvature of the other features of the map, including that of the United States.

<details>
  <summary>Prior to scaling your coordinates to a [0,1] plane, your latitude and longitude values can be projected via a Mercatur Projection using the following approach (from <a href="https://gis.stackexchange.com/questions/298619/mercator-map-coordinates-transformation-formula">https://gis.stackexchange.com/questions/298619/mercator-map-coordinates-transformation-formula</a>).  It assumes that you know the latitude and longitude of the origin point, the top left point, and the bottom right point, as well as the latitude and longitude of the point you wish to project.   (Click to reveal)</summary>
  
  let a = 6378137 (equatorial radius in meters)<br>
  let MercaturX1 = <span>\(a \times topLeftLongitude\)</span><br>
  let MercaturY1 = <span>\(a \times ln(tan(\frac{\pi}{4} + \frac{topLeftLatitude}{2}))\)</span><br>
  let MercaturX2 = <span>\(a \times bottomRightLongitude\)</span><br>
  let MercaturY2 = <span>\(a \times ln(tan(\frac{\pi}{4} + \frac{bottomRightLatitude}{2}))\)</span><br>
  <br>
  let MercaturDistance = <span>\(\sqrt{(MercatorX2 - MercatorX1)^{2} + (MercatorY2 - MercatorY1)^{2}}\)</span><br>
  let DistanceMap = <span>\(\sqrt{(bottomRightLongitude - topLeftLongitude)^{2} + (bottomRightLatitude - topLeftLongitude)^{2}}\)</span><br>
  let ScaleFactor = <span>\(\frac{MercatorDistance}{DistanceMap}\)</span><br>
  <br>
  let MercatorX0 = <span>\(a \times originLongitude\)</span><br>
  let MercaturY0 = <span>\(a \times ln(tan(\frac{\pi}{4} + \frac{originLatitude}{2}))\)</span><br>
  <br>
  let projectedLatitude = <span>\(2 \times atan(exp(\frac{ScaleFactor \times -(latitude) + MercatorY0}{a})) - \frac{\pi}{2}\)</span><br>
  let projectedLongitude = <span>\(\frac{ScaleFactor \times x + MercatorX0}{a}\)</span><br>
  <br>
  After projecting all of your coordinates, you can scale them to a [0, 1] plane as before.
  
</details>

### Extra Credit 4: Improving Accessibility
One of the challenges associated with producing visualizations is that they may not be universally productive and accessible.  For example, those with visual impairments will not benefit from this visualization.  Choose a color contrast palette with better contrast (cite any sources used when identifying such color palettes), and add a textual represnetation in the middle of each state (or pointing to the state) that indicates the percentage and winner in that state.

## What to Turn In

1. Upload one exported NetBeans project ZIP, once, on the Canvas submission page for this assignment. This page does not set file names, so name your files clearly and use the same convention throughout.
2. Inside the ZIP: your Java source files and the data files your program reads, kept in a `data` folder (the county coordinates file and the election results files you use).
3. A `README`, saved before you export, that answers every bolded question on this page and describes what you did, how you did it, and how to use your program.
4. Do not include the `algs4.jar` library. Your README tells where it must be added to the project. If your data files are very large, tell in the README where to download them instead of including them.
5. Leave out compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files (such as `nbproject/private` and `.DS_Store`), other projects, and old copies.

## Finishing Touches and Writeup 

Don't forget to test your program with several different inputs to help verify that things work the way you expect!  Think in terms of trying to break your program; if it's really hard to "trick" your program into getting the wrong answer, you've probably done a good job making your code robust.  

Also, check the [Style Guide](../Style-Guide) to make sure that you've written high quality code; make sure your code is "readable," well indented, uses good variable names, and includes good comments throughout the program.

When you're done, write a README for your project, and save all your files, before exporting your project to ZIP.  **In your README, answer any bolded questions presented on this page.**  In addition, write a few paragraphs describing what you did, how you did it, and how to use your program.  If your program requires the user to type something in, describe that here.  If you wrote functions to help solve your problem, what are they, and what do they do?  Imagine that you are giving your program to another student in the class, and you want to explain to them how to use it.  What would you tell them?  Imagine also that another student had given you the functions that you wrote for your program: what would you have wished that you knew about how to call those functions?

### Exporting your Project for Submission

Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.  **Be sure to save your README file before exporting the project, so that your work is included in the submission!** 