---
layout: assignment
permalink: /Assignments/Warmup
title: "CS173: Intro to Computer Science - Warmup"


info:
  purpose: "Check that you can use the course resources and know how to ask for help."
  goals:
    - Find the resources you need for the first week.
    - Use the syllabus to explain when work is due and how late work affects your grade.
  coursenum: CS173
  officehourspoll: "https://doodle.com/poll/kff5n5g5ca5tc6qm?utm_source=poll&utm_medium=link"
  class_notebook: "https://ursinuscollege365-my.sharepoint.com/personal/wmongan_ursinus_edu/Documents/Class%20Notebooks/CS173%20Spring%202022"
  class_notebook_name: "OneNote"
  chatname: "Microsoft Teams"
  submission: "Submit this assignment in Canvas: your survey answers, your headshot, your Rust and Python version output, your answers to the syllabus questions, and the Syllabus Quiz, plus your introduction post and a reply on the Introductions forum. There is no need to write up any documentation. You may also message me on Microsoft Teams if you have a question or want to say hello, but that is optional."
  vpn: true
  points: 20
  rubric:
    - weight: 11
      description: "Personal survey answers (questions 1 to 15)"
      preemerging: "The survey is missing or has fewer than five answers."
      beginning: "Fewer than ten questions are answered, or answers are one word."
      progressing: "Nearly all of the 15 questions are answered, with one or two skipped or too short to be useful."
      proficient: "All 15 survey questions are answered thoughtfully, including your name or pseudonym and your reason for taking the course."
    - weight: 3
      description: "Headshot attached"
      preemerging: "No picture is attached."
      beginning: "A picture is attached but it cannot be opened."
      progressing: "A picture is attached, but it is not a clear headshot of you."
      proficient: "A clear headshot is attached to the Canvas submission."
    - weight: 4
      description: "Introduction post on the Introductions forum"
      preemerging: "No introduction post is made."
      beginning: "A post exists but does not introduce you."
      progressing: "A short introduction is posted, but it has no hello or any detail about you."
      proficient: "A short introduction and hello is posted on the Canvas Introductions forum."
    - weight: 4
      description: "Reply to a classmate's introduction"
      preemerging: "No reply is posted."
      beginning: "A reply is posted but it is not on topic."
      progressing: "A reply is posted to someone who already had replies."
      proficient: "A reply to at least one classmate's introduction (preferably one without a reply yet) is posted."
    - weight: 11
      description: "Software environment: Rust (rustc and cargo)"
      preemerging: "No output from rustc or cargo is pasted."
      beginning: "Output for only one of the two commands is pasted, or it shows an error."
      progressing: "Both rustc --version and cargo --version output are pasted, but one is cut off or has no command shown."
      proficient: "The commands and their output for rustc --version and cargo --version are pasted, showing installed versions with no errors."
    - weight: 6
      description: "Software environment: Python"
      preemerging: "No output from python3 is pasted."
      beginning: "The output shows an error or no version."
      progressing: "The python3 --version output is pasted without the command shown."
      proficient: "The command python3 --version and its output are pasted, showing an installed version."
    - weight: 12
      description: "Syllabus true/false questions (1 to 5)"
      preemerging: "No answers are given, or fewer than two are right."
      beginning: "Two answers are right."
      progressing: "Three or four answers are right."
      proficient: "All five true/false answers are correct."
    - weight: 12
      description: "Syllabus facts (questions 6 to 10)"
      preemerging: "No answers are given, or fewer than two are right."
      beginning: "Two answers are right (for example, the help room or office hours)."
      progressing: "Three or four are right, with a small mistake such as the wrong slack day count."
      proficient: "All five answers are correct: the help room, office hours, tutoring link, late reduction per day, and the number of slack days."
    - weight: 10
      description: "Syllabus Quiz"
      preemerging: "The Syllabus Quiz was not taken."
      beginning: "The quiz was taken but with fewer than half of the answers correct."
      progressing: "The quiz was taken with most answers correct."
      proficient: "The Syllabus Quiz was taken in Canvas with every answer correct."
    - weight: 5
      description: "Submitted on time"
      preemerging: "Submitted more than 5 days after the due date, so most of the late penalty applies, or the deliverable had already closed."
      beginning: "Submitted 3 to 5 days after the due date (30 to 50 percent late penalty)."
      progressing: "Submitted 1 to 2 days after the due date (10 or 20 percent late penalty)."
      proficient: "Submitted by the due date, with the final version you meant to hand in."
    - weight: 5
      description: "Submission logistics"
      preemerging: "You submitted by email or elsewhere instead of Canvas, or nothing opens"
      beginning: "You submitted in Canvas, but your headshot or pasted output is not attached or cannot be opened"
      progressing: "You submitted once in Canvas with one small slip, such as the survey in a separate attachment"
      proficient: "You submitted once in Canvas, with your answers in the text box or an attached document that opens"
    - weight: 3
      description: "Documentation: answers labeled"
      preemerging: "Answers are not labeled, so it is hard to tell which question each answers."
      beginning: "Some answers are labeled by number."
      progressing: "Nearly all answers are numbered and match the question list, and the commands are shown above their output."
      proficient: "Every answer is labeled by its question number and section, and the commands are shown above their output."
    - weight: 5
      description: "All required parts included"
      preemerging: "Most parts are missing (survey, Rust and Python output, syllabus answers, quiz, discussion posts)."
      beginning: "Two or more parts are missing."
      progressing: "One part is missing."
      proficient: "The survey, headshot, discussion posts, software output, syllabus answers and quiz are all done."
    - weight: 3
      description: "Nothing extraneous"
      preemerging: "Your submission is full of unrelated material"
      beginning: "You included unrelated files or long pasted logs"
      progressing: "You included one unneeded item, such as a duplicate headshot"
      proficient: "You included only the requested items: no unrelated files and no private information beyond what the survey asks"
    - weight: 3
      description: "Organization"
      preemerging: "Your answers appear in no clear order"
      beginning: "Your sections are mixed together"
      progressing: "Your sections follow the page order, with minor spacing issues"
      proficient: "Your sections appear in page order (survey, software, syllabus), with clear spacing between them"
    - weight: 3
      description: "Naming"
      preemerging: "The submission is not identifiable as yours."
      beginning: "File names are generic (for example, image.png)."
      progressing: "Your name or chosen pseudonym is used, but file names are inconsistent."
      proficient: "Your name or chosen pseudonym is used consistently, and files have clear names in one consistent style (for example, headshot.jpg)."
  
tags:
  - introduction
  
---

The purpose of this assignment is to get us set up for the course, both by getting to know each other better, and by setting up the software environment.

## Personal Survey (5 Pts)

I gave a couple of fun facts about myself in the class, but I want to get to know you all better. So please submit answers to the following questions in your Canvas submission for this assignment.  You may also send me a private message on {{ page.info.chatname }}, but that is optional.

1.  Your Name, Your Nickname (if applicable) / Preferred Pronouns
2.  What is your reason for taking the course? (Blunt honesty is perfectly fine here, if applicable)
3.  What are you majoring in / interested in majoring in?
4.  What do you think you might want to do after Ursinus?
5.  Have you had any experience with computer science / programming? (It's okay if you haven't!)
7.  What are you most excited about in this course?
8.  What are you the most worried about in this course?
9.  A fun fact about yourself
10.  Anything else you think I should know?
11.  Please attach **a headshot** picture to your Canvas submission. I will use this to help get to know your name, but we will also use this in class to arrange groups.
12. Please post a short introduction and a hello to the class on the Canvas Introductions discussion forum.  There is also a Water Cooler discussion group that you can use for social discussions as well!
13. Please post a reply to at least one person's introduction that does not yet have a response.  If everyone has at least one reply, feel free to reply to anyone!
14.  We will be sharing work with each other through electronic means.  To protect your privacy, you are welcome to use a pseudonym on your work in lieu of your name.  Let me know if you'd like to use a pseudonym on your assignments, and what name you'll use.
15.  Are you thinking about majoring or minoring in Computer Science, Math, or Statistics?  No pressure here - if the department hosts events for students, we'd be happy to share those opportunities with you if you are interested!

## Web Poll for Office Hours

You will not be graded on this, but I want to setup my office hours so that everyone can make at least one of them. Please [click here]({{ page.info.officehourspoll }}) and select every block in which you can attend at least 30 minutes in your schedule. You may use a pseudonym or post anonymously if you wish.

## Software Environment (5 Pts)

Follow the [Lab 1 walk-through](https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-setup.md) to install Rust (Part 6) and check Python (Part 7) on your computer. If your laptop will not cooperate, open a Codespace instead; it has both ready to use. Then, in a terminal, run these three commands:

```bash
rustc --version
cargo --version
python3 --version
```

**Please paste the output of all three commands in your Canvas submission (5 pts)**. If you are having any trouble, please post to {{ page.info.chatname }}.

## Class Resources

### Class Notebook

We will use an electronic shared notebook throughout the class.  You'll be able to take notes there, see the whiteboard notes that I create, and respond to some reflective journal prompts throughout the course.  We'll use [{{page.info.class_notebook_name}}]({{ page.info.class_notebook }}), which you can access through this link.

{% if page.info.vpn %}
### VPN

You can access the Ursinus network remotely by using a Virtual Private Network (VPN).  This is a protocol and software package that connect your computer to the Ursinus network using your login and password, allowing you to access computers and resources (like library resources) that would normally require you to be physically located on the campus network.  When submitting class exercises, you will connect to the VPN so that we can authenticate and determine which student is completing which exercise.

**If you are planning to access course materials while off-campus, for example, if you are a commuting student, please install the VPN software per the instructiosn above on your computer.  I will request that you be given access to the VPN in the beginning of the semester, so you may not have access immediately on the first day.  If you find that you are unable to connect to the VPN the first time you need it for an assignment or exercise, contact me and I will reach out to Tech Support to get you access.**

If you are not a commuter student, please skip this step!
{% endif %}

## Syllabus (10 Pts)

Please take a moment to familiarize yourself with [the course syllabus]({{ site.baseurl }}). Then, **please include your answers to the following questions in your Canvas submission**

1.  True/False: If you choose to work with a buddy, you are allowed to look at your buddy's code and show them your code during labs
2.  True/False: If you choose to work with a buddy, you are allowed to look at your buddy's code and show them your code for regular assignments.
3.  True/False: You may look at a classmate's code during a regular assignment.
4.  True/False: Although I can work with my buddy on labs, we cannot email or copy each other's code directly, and our submissions should be substantially unique.
5.  True/False: I can request an incomplete if I am failing the class in order to submit assignments from earlier in the semester.
6.  Where is the help room located?
7.  When and where are my office hours?
8.  What is the link to sign up for one-on-one tutoring with the Institute for Student Success?
9.  What is the grade reduction per day for late work?
10.  How many slack days do you have to use throughout the semester for extensions?
<!--11.  What happens if you show up after the lecture has already started?-->
<!--12.  Extra credit (+2) Send me a selfie of yourself inside of the help room.-->

### Syllabus Quiz

Take the Syllabus Quiz in Canvas.  It is built from this course's syllabus, so read the parts about late work, when assignments close, the On-Time Submissions category, and final exams week first.  These are the questions it asks about those policies, and you will pick your answers in Canvas:

1.  How much is taken off a late deliverable for each day it is late?
    - a) 5% per day
    - b) 15% per day
    - c) 20% per day
    - d) 10% per day

2.  When does a deliverable close, so that Canvas no longer accepts it?
    - a) 10 days after its due date, or the last class day if that comes first
    - b) The day after it is due
    - c) It never closes, so I can submit at any time
    - d) 15 days after its due date

3.  How does the On-Time Submissions category affect my grade?
    - a) It is worth 20% of the final grade, and it only counts missed deliverables
    - b) It is worth 10% of the final grade, and each late item takes 1 point off it
    - c) It is extra credit and cannot lower my grade
    - d) It is worth 10% of the final grade, and each late item takes 5 points off it

4.  Will work be accepted during final exams week or after the final class meeting?
    - a) Yes, with the usual late penalty
    - b) No. Nothing is accepted then, even with a late penalty or an accommodation
    - c) Yes, if I email the instructor first
    - d) Only during final exams week, not after it

## What to Turn In

Everything goes in one Canvas submission for this assignment. There is no ZIP and no documentation to write.

1. Your answers to the 15 survey questions, typed in the text box or in one attached document. This page does not set file names, so name your files clearly and use the same convention throughout.
2. Your headshot, attached as an image file such as `headshot.jpg`.
3. The output of `rustc --version`, `cargo --version` and `python3 --version`, pasted as text, with each command shown above its output.
4. Your answers to syllabus questions 1 to 10, and a completed Syllabus Quiz (taken in Canvas).
5. Two posts on Canvas, made outside your submission: your introduction on the Introductions forum, and a reply to a classmate's introduction.
6. Leave out anything that is not asked for here.
