---
layout: assignment
permalink: /Labs/CodeReview
title: "CS173: Intro to Computer Science - Code Style and Review"


info:
  coursenum: CS173
  points: 100
  goals:
    - To identify good code style
    - To identify instances of code style that could be improved
    - To articulate the benefits of good and consistent coding style
  rubric:
    - weight: 14
      description: "Review report for partner 1"
      preemerging: "No report for partner 1, or it is less than a paragraph."
      beginning: "A short report with fewer than three things done well or fewer than three to improve."
      progressing: "A report of about a page with three done well and three to improve, but some items are vague or do not cite the Style Guide."
      proficient: "A report of at least one page with at least three specific items done well and at least three specific items to improve, each tied to the Style Guide."
    - weight: 14
      description: "Review report for partner 2"
      preemerging: "No report for partner 2, or it is less than a paragraph."
      beginning: "A short report with fewer than three things done well or fewer than three to improve."
      progressing: "A report of about a page with three done well and three to improve, but some items are vague or do not cite the Style Guide."
      proficient: "A report of at least one page with at least three specific items done well and at least three specific items to improve, each tied to the Style Guide."
    - weight: 6
      description: "Reports cover the style categories"
      preemerging: "The reports do not mention indentation, documentation, control flow, naming or testing."
      beginning: "One or two categories are covered."
      progressing: "Three or four categories are covered."
      proficient: "The reports cover indentation, documentation, control flow, naming and testing, with a real example from the code for each."
    - weight: 3
      description: "Partners' names listed"
      preemerging: "No names are listed."
      beginning: "One partner is named."
      progressing: "Both partners are named, but not matched to their report."
      proficient: "Both partners are named in the README and matched to the report you wrote and the one you received."
    - weight: 6
      description: "Feedback you received is included"
      preemerging: "No received feedback is included."
      beginning: "Feedback from one partner is included."
      progressing: "Feedback from both partners is included but was paraphrased."
      proficient: "The reports received from both partners are included in full."
    - weight: 17
      description: "Code revision follows the feedback"
      preemerging: "The project is unchanged, or the revision made code quality lower than the original."
      beginning: "A few small changes were made, but none is tied to a point in the reports."
      progressing: "At least some of the feedback received was applied, with some points left unaddressed and not explained."
      proficient: "Each applicable point of feedback was applied to the project, and any point not applied has a reason in the README."
    - weight: 6
      description: "Revised program still works and style improved"
      preemerging: "The program no longer compiles or runs."
      beginning: "The program runs, but style problems the reports named remain."
      progressing: "The program runs and most reported style problems are fixed."
      proficient: "The program runs the same as before, and the reported style problems are fixed (indentation, one return per function, comments, names)."
    - weight: 6
      description: "README describes the revisions"
      preemerging: "The README is missing or blank."
      beginning: "The README names the project but does not say what changed."
      progressing: "The README lists the changes, but not which feedback each came from."
      proficient: "The README lists each revision, links each one to the feedback that led to it, and describes the benefit of the change."
    - weight: 5
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days after the due date, so most of the late penalty applies, or the deliverable had already closed."
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)."
      progressing: "Submitted 1 to 2 days after the due date (10 or 20 percent late penalty)."
      proficient: "Submitted by the due date, with the final version you meant to hand in."
    - weight: 4
      description: "Submission logistics"
      preemerging: "You submitted in the wrong place or in a format that cannot be opened (a ZIP export of the revised NetBeans project with the README, saved before exporting), or no submission can be found"
      beginning: "You submitted in the right place, but more than one thing is wrong, such as the wrong file type, several competing submissions, or a file that does not open"
      progressing: "You submitted as directed (a ZIP export of the revised NetBeans project with the README, saved before exporting) with one small slip, such as an extra duplicate submission or one file that needed a second try"
      proficient: "You submitted once, in the right place and format (a ZIP export of the revised NetBeans project with the README, saved before exporting), and everything opens without any trouble"
    - weight: 4
      description: "Documentation"
      preemerging: "Your revised code has no comments"
      beginning: "Some of your functions have comments"
      progressing: "Your functions have Javadoc comments, but you did not explain the inner steps"
      proficient: "Your functions have Javadoc comments and you explained the inner steps, so the code reads as a narrative"
    - weight: 4
      description: "All required files included"
      preemerging: "You left out most of the five items in What To Turn In"
      beginning: "You left out two or more of the five items"
      progressing: "You left out one of the five items"
      proficient: "You included all five: partner names, comments sent, comments received, revisions, and the revised project"
    - weight: 4
      description: "Nothing extraneous"
      preemerging: "Your partners' project files are still included, or your submission is mostly clutter"
      beginning: "Some of a partner's code or other unneeded items remain"
      progressing: "You included one small unneeded item"
      proficient: "You included only your own revised project and review documents: you removed your partners' work, and there is no build output or IDE files"
    - weight: 4
      description: "Organization"
      preemerging: "Your reports and project are mixed together with no structure"
      beginning: "Your reports are included but are hard to find"
      progressing: "Your reports are in their own folder or section with minor issues"
      proficient: "Your reports sent, reports received, and project are in clearly separate places, with consistent formatting"
    - weight: 3
      description: "Naming"
      preemerging: "Files and reports have no identifying names."
      beginning: "Some files are named, but it is unclear which report is for which partner."
      progressing: "Files are named by partner, with an inconsistent naming style."
      proficient: "Reports are named so it is clear which partner each is from or to, and names in the revised project follow one consistent convention."

tags:
  - testing
  
---

In this lab, you will review a code sample from each partner in your group, identify good examples of [code style](../Style-Guide), and make recommendations for improvement.  When you receive these recommendations from each partner, implement them in your NetBeans project and submit your chosen project along with the report you received.

You will work in groups of three in this lab, so that each person will review the code of two other people, and receive feedback from two others as well.

## What to Do
Choose one of your recent NetBeans projects (a lab or an assignment), and exchange it with your partners, one-at-a-time.  You can do this by sharing your screen with them via a Zoom or Google Hangouts connection.  While your partner is reviewing your project, you can review theirs.

Write a report of at least one page for each partner's work, commenting on their coding style.  Use the style guide to inform your evaluation.  Specifically, you should highlight at least three items that were done well in terms of code readability and style, plus at least three items that could be improved.  You will be asked to make the changes from your partner's feedback, so the more detailed and specific you can be about what to do, the easier it will be for your partner (and, in turn, for you!).  

Some specific items you might seek to highlight include:

- **Indentation:** Is the use of indentation and curly braces ("brackets") consistent?  Do all code blocks (loops, conditionals, and functions) use brackets in the appropriate places?
- **Documentation:** It's important to comment your code so that there is a narrative for your reader to follow what has been implemented.  You should be able to read the code and understand each major step through its comments.  It is also important to comment each function with its purpose, input parameters, assumptions (for example, should one those parameters be a positive integer?), and return value.  
- **Control Flow:** Every non-void function should have **exactly one** `return` statement.  Set your return value throughout the function, and then return at the end.
- **Naming:** Is the capitalization of function and variable names consistent, and do those names make sense?  Single letter variable names are sometimes appropriate (like a `for` loop using `i` as its counter variable), but generally variable names should tell you something about what kind of value they take, and what its purpose is.
- **Testing:** Are test cases included with the project?  Do those test cases include a variety of inputs, including good boundary cases for the code being tested?  A good way to check for the quality of test cases is to ask yourself whether they seem to be trying to "break" the program, or "prove" that the program works.  We can't be sure that a program is perfect just because it passes some test cases, because it is not possible to test every possibility in every environment.  Because of this, it is good to think of yourself like a detective when it comes to writing test cases, and identifying as many different kinds of inputs as possible that will make the code fail.  You will write better functions if you can write them to pass those boundary tests.  Many developers even write their test cases **first** and then write the code itself; this is called [Test-Driven Development](https://en.wikipedia.org/wiki/Test-driven_development)!

When you are finished writing your reports, exchange each with the appropriate partner.  Each partner should take turns sharing their screen and allowing the other partners to discuss the code and their reports as a group together.

Remove the work you received from your partners when finished.  Any work shared with you by a partner for this lab should not be used, shared, or viewed in any way other than for purposes of this code review lab activity.

**You will submit your revised NetBeans project and a README that includes the names of your partners and the feedback you received from each of them.**

## A Word about Code Reviews

Sharing your code with others in a [code review](https://en.wikipedia.org/wiki/Code_review) for feedback can feel unnatural at first, since you are exposing your creative effort to others for their opinions.  Writing code is indeed a creative process, and it reveals something about the way each individual thinks about solving problems.  One important thing to remember is that the code review process does not exist to critique one's approach to problem solving; instead, the goal is to find bugs or vulnerabilities in that code, and to help elevate everyone's coding quality by discussing best practices as a group.  I remember learning programming the first time and wondering "am I really doing this correctly?"  Code review offers a peer review process that is intended not to critique your work, but rather to offer opportunities to elevate your code quality in ways you might not have considered before.  Computer Science and software development are collaborative disciplines and activities, and writing code that is easy to share with others benefits your team and your software's users.  Remember that it is not personal: it is about helping each other to make good code even better.

## Exporting your Project for Submission

When you're done, write a README for the project you modified that describes the revisions you made from the reports you received.  Also include the reports you wrote for your partners, and the reports that you received from them.  Be sure to save all your files before exporting your revised NetBeans project to ZIP.  In your README, answer any bolded questions presented on this page.  Here is a [video tutorial](../Modules/IDE/Module2) describing how to write a README for your project, and how to export it.

## What to Turn In

In summary, your submission should include:

1. The names of your partners
2. The comments you sent to each of your partners
3. The comments you received from each partner
4. The revisions you made to your project
5. Your revised project

Submit these once, as one exported NetBeans project ZIP on the Canvas submission page for this lab. This page does not set file names, so name your files clearly. The ZIP holds your revised project and a saved `README` with items 1 to 4, and your report for each partner is a separate file whose name makes clear which partner it is for. Leave out your partners' projects, compiled `.class` files, the `build/` and `dist/` folders, and IDE and operating system files. Each of you submits your own ZIP.
