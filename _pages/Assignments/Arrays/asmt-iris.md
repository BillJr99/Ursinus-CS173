---
layout: assignment
permalink: /Assignments/Iris
title: "CS173: Intro to Computer Science - The Iris Dataset"

info:
  coursenum: CS173
  points: 100
  purpose: "To read a file of records, summarize it with dictionaries and averages, and use the summary to make a prediction."
  goals:
    - To read and process a CSV file
    - To group data in records, lists, and dictionaries
    - To use a library to plot data
    - To reflect on the ethical use of learning algorithms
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
        one: "Submitted two or more days late, or not at all."
        two: "Submitted up to one day late."
        three: "Submitted on or before the due date and time."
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
    - weight: 10
      description: Flower Record
      preemerging: No record
      beginning: Loose lists are used
      progressing: A record exists, with missing fields
      proficient: A Flower dataclass has the four measurements and the species, and a method that returns the measurements as a list
    - weight: 10
      description: read_flowers
      preemerging: The file is not read
      beginning: The file is read but not split
      progressing: Records are made, but blank lines crash it
      proficient: Reads the headerless CSV with the csv module, skips blank lines, converts numbers with float, and returns a list of Flower
    - weight: 10
      description: centroids
      preemerging: No function
      beginning: One species only
      progressing: All species, with a wrong average
      proficient: Returns a dictionary from each species to the list of its four average measurements, for any number of species
    - weight: 5
      description: Use of First Draft Feedback
      preemerging: The final draft leaves the issues raised in the feedback unchanged
      beginning: You started a revision, but the main issue remains
      progressing: You addressed the main issue, but some feedback still applies
      proficient: Your revisions address the feedback on your first draft
    - weight: 10
      description: distance
      preemerging: No function
      beginning: A one-dimensional distance
      progressing: The formula is wrong for four dimensions
      proficient: distance(a, b) is the square root of the sum of squared differences, for lists of any equal length
    - weight: 10
      description: classify
      preemerging: No function
      beginning: Always returns one species
      progressing: Returns the nearest, but misses a tie or a loop edge
      proficient: classify returns the species whose centroid is nearest to the measurements, with a loop that keeps the best so far
    - weight: 5
      description: Scatter Plot
      preemerging: No plot
      beginning: A plot with no labels
      progressing: Labeled axes, without species
      proficient: A matplotlib scatter of two measurements, colored by species, with axis labels and a legend, saved as iris.png
    - weight: 10
      description: Tests
      preemerging: No tests
      beginning: One test
      progressing: Tests on the real file only
      proficient: Tests for each function using a small CSV made in the test (including a blank line), and one on the real data
    - weight: 5
      description: Submitted on time
      preemerging: Not submitted before it closes, 10 days after the due date.
      beginning: Submitted two or more days late, before it closes. The 10% per day late penalty also applies.
      progressing: Submitted up to one day late. The 10% late penalty also applies.
      proficient: Submitted on or before the due date and time.
    - weight: 5
      description: "Submission Logistics: All Files Included"
      preemerging: Several required files are missing, so the work cannot be run or graded
      beginning: One or two required files are missing, and the grader had to ask for them
      progressing: All required files are present, with a minor omission (such as the README or a test file)
      proficient: Every file the instructions list is in the repository, and the repository address was submitted as directed
    - weight: 5
      description: "Submission Logistics: Nothing Extraneous"
      preemerging: The repository holds build output, editor files, secrets, or copied code that is not yours
      beginning: Build output or stray files (such as target/, __pycache__/, or .DS_Store) are committed
      progressing: One unneeded file is present
      proficient: Only the requested files are committed, and build output and editor files are ignored by .gitignore
    - weight: 5
      description: Documentation
      preemerging: There is no README and no comments
      beginning: The README or the comments are present but do not describe the work
      progressing: The README describes the work and answers most questions, and comments are present but mostly restate the code
      proficient: The README describes what was done and how to run it and answers every question, and comments explain non-obvious steps and every function has a doc comment
    - weight: 5
      description: Organization and Naming
      preemerging: Files and folders are named so that their purpose cannot be told
      beginning: Names are inconsistent, or files are in the wrong folders
      progressing: Names are clear, with a few that depart from the conventions in the instructions
      proficient: Files, folders, functions and variables are named as the instructions direct and by Python conventions, and the repository is easy to navigate
    - weight: 5
      description: Code Style
      preemerging: The code is not formatted and departs significantly from the style guide
      beginning: The code is only partly formatted
      progressing: The code is formatted with ruff, with minor departures
      proficient: The code is formatted with ruff, has no compiler or linter warnings, and follows the course style guide
  readings:
    - rtitle: "File I/O Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-files.md"
    - rtitle: "Records Walk-Through (LiaScript)"
      rlink: "https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-records.md"
  questions:
    - "What do you notice about how well the species separate?"
    - "Why does this count look better than it should?"
    - "What steps can developers take to ensure that they are equitable when classifying data?"

tags:
  - files
  - records
  - python

---

## Purpose

The [Iris Flower Dataset](https://en.wikipedia.org/wiki/Iris_flower_data_set) is a classic dataset, collected by the biologist R. A. [Fisher](https://en.wikipedia.org/wiki/Ronald_Fisher) to show how measurements can tell species apart. In this assignment, you will read the data from a file, group it into records, compute the center of each species, and predict the species of a new flower from its measurements. You will use records, dictionaries, files, and libraries together, and finish with a plot and a discussion of the ethics of learning from data.

Read the [File I/O walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-files.md), the [Records walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-records.md), and the [Lists and Dictionaries walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-python-lists.md) first. The help fades as you go: the record and file reader are given, the centroids have a signature, and the classifier and plot are goal-only.

## Background

There are 150 flowers, 50 from each of three species: setosa, versicolor, and virginica. Each row gives four measurements in centimeters (sepal length, sepal width, petal length, petal width) and the species. We will use the idea of a *centroid*: the average of a group, one number for each measurement. A new flower is predicted to be the species whose centroid is nearest to it, measured as the straight-line distance in four dimensions.

Download the data: on the [Iris download page](http://archive.ics.uci.edu/ml/datasets/Iris), choose `Data Folder` and save `iris.data` into a `data` folder in your project. It is a CSV file with **no header line**, and it has a few blank lines at the end. Each line looks like `5.1,3.5,1.4,0.2,Iris-setosa`. Open it in a spreadsheet first, and plot any two columns. **What do you notice about how well the species separate?**

## What to Do

Run every `python3`, `pytest`, `ruff`, and `pip` command in the course container from [Lab 2](Containers), with the `run` script: from a project folder, `run python3 ...`.


In your `cs173-labs` repository, make `data/iris` with `iris.py`, `test_iris.py`, and a `data` folder. The course container already has `matplotlib`, `pytest` and `ruff`. A `pip install` you run inside the container is gone when the container exits, because the container is thrown away, so use the image's own tools. The `csv` and `statistics` modules come with Python.

### Part 1: The record and the reader (given in full)

```python
import csv
from dataclasses import dataclass


@dataclass
class Flower:
    sepal_length: float
    sepal_width: float
    petal_length: float
    petal_width: float
    species: str

    def measurements(self):
        """Return the four numbers as a list."""
        return [self.sepal_length, self.sepal_width, self.petal_length, self.petal_width]


def read_flowers(path):
    """Return a list of Flower records from a headerless CSV file, skipping blank lines."""
    flowers = []
    with open(path, newline="") as f:
        for row in csv.reader(f):
            if len(row) == 5:
                numbers = [float(x) for x in row[:4]]
                flowers.append(Flower(*numbers, row[4].strip()))
    return flowers
```

Type it in, and read it line by line. `csv.reader` splits each line at the commas, a blank line becomes an empty row (which the `if` skips), and `Flower(*numbers, ...)` spreads the four numbers into the four fields. Print the length of the list (150), and write a test with a small CSV that you make in the test with `tmp_path`, with a blank line in it.

### Part 2: The centers (signature given)

```python
def centroids(flowers):
    """Return a dictionary from species to the list of average measurements of that species."""
```

First group the flowers by species in a dictionary of lists (`by_species.setdefault(flower.species, []).append(flower)` does this in one line). Then, for each species, average each of the four measurements. `statistics.mean` finds an average, and `zip(*lists_of_four)` turns a list of rows into a list of columns, as you will see if you print it. For the real data, you should get about `[5.01, 3.42, 1.46, 0.24]` for setosa, `[5.94, 2.77, 4.26, 1.33]` for versicolor, and `[6.59, 2.97, 5.55, 2.03]` for virginica.

### Part 3: Predict a species (goal only)

Write `distance(a, b)`, the straight-line distance between two lists of the same length (the square root of the sum of the squared differences, with `math.sqrt`), and `classify(measurements, centers)`, which returns the species with the nearest centroid. It is the same "keep the best so far" loop that you used to find the darkest character in the ASCII art assignment. Test it on the real data: a flower measuring `[5.0, 3.4, 1.5, 0.3]` is a setosa, and `[6.5, 3.0, 5.5, 2.0]` is a virginica. Then count how many of the 150 flowers it classifies correctly. **Why does this count look better than it should?** (Think about which flowers helped to make the centroids.)

### Part 4: Plot it (goal only)

Use `matplotlib` to make a scatter plot of petal length against petal width, with one color for each species, axis labels, and a legend (`plt.scatter(..., label=species)`, then `plt.legend()`). Save it as `iris.png`. Use `matplotlib.use("Agg")` so that it works without a screen. Say in your README which species overlap, and what that means for your classifier.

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


## What to Turn In

Push your work to your `cs173-labs` repository and submit its address. It must contain `data/iris/iris.py`, `test_iris.py`, `iris.png`, `requirements.txt`, the data file, and `README.md` with your answers to every bolded question. No `.venv/` or `__pycache__/`.

**First draft:** a plan and a working start (see the scoring guide above) are due on the first draft date.

## How It Is Graded

The rubric lists each function, your plot, and your tests, and the submission practices for every assignment: on time, all files, nothing extraneous, documented, named, and organized.

## Self-Check

- [ ] `pytest` passes, and `ruff check .` reports nothing.
- [ ] The three centroids match the values above.
- [ ] `iris.png` has labeled axes and a legend.
- [ ] The README answers every bolded question, including the two ethics questions.
- [ ] `git status` is clean.
