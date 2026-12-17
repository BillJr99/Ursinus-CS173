---
layout: assignment
permalink: /Projects/Final
title: "CS173: Intro to Computer Science - Final Project"


info:
  coursenum: CS173
  points: 100
  goals:
    - To demonstrate the fundamental concepts of programming in a unified project
    - To work effectively as a member of a small group using collaborative tools for software development
  rubric:
    - weight: 8
      description: "The project submitted is substantially consistent with the proposal that the instructor approved"
      preemerging: "There was no approved proposal, or the project has no relation to it"
      beginning: "A proposal was approved, but the project differs in its main goal"
      progressing: "The project matches the proposal with one feature dropped or changed without telling the instructor"
      proficient: "The project matches the approved proposal, and any change was agreed to by e-mail"
    - weight: 12
      description: "Includes at least one class besides main with a constructor, accessor and mutator functions, and private variables, and at least one non-static method"
      preemerging: "There is no class besides the one with main"
      beginning: "An extra class exists, but its variables are public or it has no constructor"
      progressing: "An extra class has a constructor and private variables, but accessors, mutators or a non-static method are missing"
      proficient: "An extra class has a constructor, private variables, accessors and mutators, and at least one non-static method, and main uses it"
    - weight: 8
      description: "Takes input from a text file to initialize at least some variables"
      preemerging: "No file input is used"
      beginning: "A file is read, but the values are not used"
      progressing: "A file initializes some variables, but the path only works on your machine or a missing file crashes it"
      proficient: "A text file included in the project initializes variables, with a relative path and a clear message if the file is missing"
    - weight: 5
      description: "Includes a loop and a conditional"
      preemerging: "Neither is present"
      beginning: "One of the two is present"
      progressing: "Both are present, but one is trivial or never runs"
      proficient: "Both a loop and a conditional do real work in the project"
    - weight: 8
      description: "Uses functions to break up complex work, so that main is small"
      preemerging: "Almost all code is in main"
      beginning: "A few functions exist, but main is still long"
      progressing: "Most work is in functions, with one long function left"
      proficient: "Each task is its own short function, and main only calls them in order"
    - weight: 10
      description: "Includes unit tests with multiple tests per function, including boundary cases"
      preemerging: "No unit tests are present"
      beginning: "A few trivial tests exist for some functions"
      progressing: "Tests exist for most functions, but boundary cases are missing for several"
      proficient: "Every non-main function has several tests with boundary cases, and they pass"
    - weight: 8
      description: "The program runs and works as proposed"
      preemerging: "It does not compile or run"
      beginning: "It runs, but the main features fail"
      progressing: "It runs and most features work, with one failing feature or crash on an unusual input"
      proficient: "It runs, every proposed feature works, and bad input is handled without a crash"
    - weight: 8
      description: "Each member of the group has a speaking role in the live presentation"
      preemerging: "There was no presentation, or the project was not presented"
      beginning: "Only one member spoke"
      progressing: "All members spoke, but one role was very short or the demo did not run"
      proficient: "Every member has a speaking role, and the presentation shows the program running and explains the design"
    - weight: 8
      description: "Each member makes meaningful contributions, shown by commits or initials in code comments"
      preemerging: "There is no record of who wrote what"
      beginning: "Only one member has commits or comments"
      progressing: "Every member has contributions, but one is minor"
      proficient: "Every member has several meaningful commits (or initialed code sections) across the project"
    - weight: 4
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days after the due date, not submitted before the 10 day lock, or turned in during finals week"
      beginning: "Submitted 2 to 5 days after the due date, so the 10% per day late penalty applies"
      progressing: "Submitted within one day after the due date, so one 10% late penalty applies"
      proficient: "Submitted on or before the due date and time"
    - weight: 4
      description: "Submission logistics"
      preemerging: "You submitted nothing in the place the directions name, or your file cannot be opened"
      beginning: "You submitted in the wrong place or form (for example separate uploads from each member, or a link to a private repository), or the link or file opens only after you are asked to fix it"
      progressing: "You submitted in the right place and form, with one small slip: a team member is missing from the submission or the link needs a request for access"
      proficient: "Your team submitted once, in the right place and form: one submission listing 2 or 3 members, with a link or ZIP that opens"
    - weight: 5
      description: "Documentation"
      preemerging: "You included no README and your functions have no comments"
      beginning: "Your README does not say what the project does or how to run it, or only a few functions have comments"
      progressing: "Your README describes the project and how to run it, and most functions have javadoc comments, with one gap"
      proficient: "Your README says what the project does, how it works, how to run it and what each member did, and every function has a javadoc comment"
    - weight: 3
      description: "All required files included"
      preemerging: "Most of the items under What to Turn In are missing, or your submission does not open"
      beginning: "You included about half of the required items: the project code, the text input file, the unit tests, and the README"
      progressing: "You included every required item except one, or one required item is empty or will not open"
      proficient: "You included every required item, and each one opens: the project code, the text input file, the unit tests, and the README"
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "Your submission is mostly clutter: compiled .class files, build or dist output, OS or editor files, or other projects, or several old copies of your work"
      beginning: "You included several unrelated items: compiled .class files, build or dist output, OS or editor files, or other projects"
      progressing: "You included one stray item (for example one duplicate, one OS or editor file, or one build folder)"
      proficient: "You submitted only the required items: no compiled .class files, build or dist output, OS or editor files, or other projects, no duplicate or old copies, and no passwords or keys"
    - weight: 3
      description: "Organization"
      preemerging: "Your code is hard to read: indentation and spacing are missing or inconsistent"
      beginning: "Your indentation and spacing are mostly appropriate with several inconsistencies"
      progressing: "Your indentation and spacing are consistent with one or two exceptions, and your files are in sensible folders"
      proficient: "Your indentation and spacing are consistent everywhere, and your files are in a clear project layout"
    - weight: 3
      description: "Naming"
      preemerging: "Names are mostly unclear or single letters"
      beginning: "Some names are meaningful, but the style is inconsistent across the project"
      progressing: "Names are meaningful and consistent, with a few exceptions"
      proficient: "Variables and functions have meaningful names in one reasonable convention of the team's choosing, applied consistently, and files and classes are named for what they hold"
  contract:
    a: 
    - "Each item required for a grade of B is included"
    - "The project contains at least one class with a constructor, accessor/mutator functions, and private variables"
    - "The group consists of at least 2 and no more than 3 members"
    - "The project submitted was substantially consistent with the project proposed to and approved by the Professor"
    b:
    - "Each item required for a grade of C is included"
    - "The project includes appropriate unit tests, including multiple tests for each function as required to demonstrate functionality with boundary case inputs"
    - "An appropriate README writeup is included"
    - "A project proposal was submitted and approved by the Professor"
    - "Code is appropriately documented including javadoc documentation for each function"
    c:
    - "Each item required for a grade of D is included"
    - "Each member of the group has a speaking role during the presentation"
    - "The project includes a loop and a conditional"
    - "The project uses functions to break up complex functionality, such that the main function is relatively small in size and scope"
    - "Code is properly indented and spaced"
    - "Variable and function names are meaningful and consistently written in terms of character case"
    d:
    - "Each member of the group makes meaningful contributions to the implementation of the project, demonstrated through version control commits or comments in the code"

tags:
  - project
  
---

In this project, you will propose a topic of your choosing and a group of at least 2 and up to 3 total members.  The project must be approved by the instructor before it may commence, but the topic is entirely up to you.  Multidisciplinary projects with a broader impact are encouraged, and you are welcome to collaborate with a stakeholder outside the department for inspiration on potential projects (this person is not to contribute code, only disciplinary context).

In addition to the class in which you will write your `main()` function, your project should include and utilize at least one additional class with at least one constructor and at least one non-static method inside.  Your project will take input from a text file to initialize at least some of your variables.

You may use git or another version control system to coordinate between your team.  **Each student shall contribute by checking in meaningful contributions to the project on the version control system.  If a version control system is not used, code sections should be commented with the initials or recognized pseudonym of the student.**

Finally, prepare as a team a project presentation that you will present live to the class for final presentations.  **Each student must have a speaking role** at the presentation.

## Group Formation and Proposal (10 Points)

To form a group, students should draft a text document including the names of all students in the group, a summary of the proposed project, and a breakdown of each student's responsibilities on the team.  **Each student** should send this identical document to me for approval via e-mail.  I will respond via e-mail to the **entire** group notifying them that the project has been approved, and which members are on the team.  If I add or remove members from the team, I will notify the entire group via e-mail.  This shall constitute agreement of the project responsibilities by all members of the team.

Students who do not submit the proposal document described above (even if they are named in another group's proposal) within 3 days of the project hand-out date will be assigned to a group and notified via e-mail.  Students will not receive credit for the proposal in this situation.

Should a member of the team fail to participate to the standards set in the proposal document described above, one or more members of the group shall notify that student via e-mail of specific tasks from the proposal document that have been agreed to, along with a deadline to communicate with the group (copy me on the e-mail message).  If the student does not respond within 2 days of that message, the group should notify me via e-mail, and I will investigate and, if appropriate, I may re-organize the team by moving one or more members to other groups (whom I will notify via e-mail), or by removing the student from the group (whom I will notify via e-mail).  

## What to Turn In

1. One submission for the whole team on the Canvas submission page for the final project, listing every member (2 or 3). Only one member uploads it. Submit a ZIP of your project or a link to a repository the instructor can open. This page does not set file names, so name your files clearly and use the same convention throughout.
2. Inside: the project code (your `main` class and at least one more class), the text input file the program reads, your JUnit tests, and a `README` that says what the project does, how it works, how to run it, and what each member did.
3. Slides are not a graded file. If you use slides for the live presentation, include them as a PDF in the ZIP.
4. Leave out compiled `.class` files, the `build/` and `dist/` folders, IDE and operating system files, other projects, and old copies. If you submit a repository, keep these out of it with a `.gitignore` file, and do not link a private repository.
5. The proposal is a separate earlier deliverable: each member emails the group document to the instructor as described in the proposal section above.

## Version Control (15% Extra Credit)

See [this video](../Modules/Github/Module) for more information on using Git as a version control system to synchronize your project with your partners, and [this video](https://www.youtube.com/watch?v=5rgp8HkRTzc) for a tutorial on using Git with NetBeans.

