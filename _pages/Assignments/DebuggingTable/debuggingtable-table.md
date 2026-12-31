---
layout: assignment
permalink: /Assignments/DebuggingTable
title: "CS173: Intro to Computer Science - Debugging Table"


info:
  purpose: "Build a reference you can use when a programming error recurs."
  goals:
    - Describe the symptoms of each error you encounter.
    - Explain how you identified and corrected the error.
  coursenum: CS173
  points: 10
  contract:
    a: 
    - "At least five new entries are made into the Debugging Table"
    - "Each entry contains a description of the error, and a brief explanation about how to fix the error"
    - "At least 80% of the explanations on how to correct the errors are correct"
    b:
    - "At least three new entries are made into the Debugging Table"
    - "Each entry contains a description of the error, and a brief explanation about how to fix the error"
    - "At least 70% of the explanations on how to correct the errors are correct"
    c:
    - "At least two new entries are made into the Debugging Table"
    - "Each entry contains a description of the error, and a brief explanation about how to fix the error"
    - "A reasonable effort is made to describe how to fix each of the errors encountered, even if the explanation is incorrect"
    d:
    - "At least one new entry is made into the Debugging Table"
    - "The entries do not contain both a description of the error and a brief explanation about how to fix the error"
  rubric:
    - weight: 22
      description: "Number of new entries"
      preemerging: "No new entries"
      beginning: "1 new entry"
      progressing: "2 or 3 new entries"
      proficient: "5 or more new entries (3 earns a B and 2 earns a C on the page's contract)"
    - weight: 15
      description: "Each entry describes the error"
      preemerging: "Entries do not describe the error"
      beginning: "Some entries describe the error, such as the compiler message or screenshot"
      progressing: "Most entries describe the error"
      proficient: "Every entry describes the error with the message or a screenshot and the code that caused it"
    - weight: 23
      description: "Each entry explains how to fix the error, correctly"
      preemerging: "No explanations of the fix"
      beginning: "Fixes are given for some entries or are mostly wrong"
      progressing: "At least 70% of the explanations are correct"
      proficient: "At least 80% of the explanations are correct and say what changed and why it worked"
    - weight: 8
      description: "Entries are new errors"
      preemerging: "Entries repeat the same error"
      beginning: "Several entries are duplicates"
      progressing: "One entry is a duplicate"
      proficient: "Every entry is a different new error you encountered"
    - weight: 7
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days late, or not submitted"
      beginning: "Submitted 3 to 5 days late"
      progressing: "Submitted 1 to 2 days late"
      proficient: "Submitted by the due date (late work loses 10% per day, closes after 10 days, and nothing is accepted in finals week)"
    - weight: 5
      description: "Submission logistics"
      preemerging: "Your table is not in the class notebook, or the link does not work"
      beginning: "Your table is in the class notebook, but in the wrong place"
      progressing: "Your table is in the class notebook, with a small problem such as a broken image"
      proficient: "You submitted your table to your class notebook in the right place, and every screenshot and entry opens"
    - weight: 5
      description: "Documentation"
      preemerging: "Your entries have no context for the code"
      beginning: "Your entries give little context for the code"
      progressing: "Your entries show the code that was wrong and the correction"
      proficient: "Your entries show the code that was wrong and the fixed code, like the example on the page"
    - weight: 5
      description: "All required entries included"
      preemerging: "Most required entries are missing"
      beginning: "Some entries are missing parts"
      progressing: "All entries are present with a minor omission"
      proficient: "Every entry listed for your target grade is present and complete"
    - weight: 3
      description: "Nothing extraneous included"
      preemerging: "Unrelated content fills the table"
      beginning: "Several unrelated entries"
      progressing: "One unrelated entry"
      proficient: "Only debugging entries are present, with no unrelated content"
    - weight: 4
      description: "Organization"
      preemerging: "Your entries are mixed together with no order"
      beginning: "Your entries are in order but run together"
      progressing: "Your entries are separated, with an inconsistent format"
      proficient: "Your entries are clearly separated, in the order you met them, in a consistent format"
    - weight: 3
      description: "Naming"
      preemerging: "Entries have no labels"
      beginning: "Few entries have labels"
      progressing: "Most entries are labeled"
      proficient: "Each entry has a short title (or the error name) so it can be found later"
    
tags:
  - debuggingtable
  
---

## Debugging Table

Please submit to your class notebook your Debugging Table.  The Debugging Table is a list of errors, which you can write down or screen-shot, along with an explanation of the error and how you fixed it.  The format is up to you, but a reasonable entry might look like this:

```
error[E0425]: cannot find value `y` in this scope
 --> example.rs:4:20
  |
4 |     println!("{}", y);
  |                    ^ help: a local variable with a similar name exists: `x`

I had made a variable x in the following example, but accidentally printed a variable called y.
Since y did not exist, the print statement on line 4 of my example.rs file failed.
I changed this to print x instead, and it worked!

let x = 99;
println!("{}", y);
```

You should have one such entry for each new error that you encounter.

## What to Turn In

1. Add your entries to the Debugging Table page in your class notebook (a page, not a file upload). This is where the table is turned in, and there is no ZIP.
2. Each new error gets one entry with a short title (such as the error name), the error message as text or a screenshot, what caused it, and how you fixed it.
3. Do not repeat errors that are already in the table, and do not add unrelated notes to it.
