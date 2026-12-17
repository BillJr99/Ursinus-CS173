# Forking This Course Repository

This guide is for an instructor who wants to reuse this course repository for a
course of their own. It covers how to copy the repository, point it at your own
site, fill in your own term, run it locally, and publish the schedule to Canvas.

Every course repository in this family has the same layout and the same tools,
so this file is identical in all of them. Where a step names a file, the path
is relative to the root of the repository.

## What you get

This repository is a Jekyll website served by GitHub Pages.

- `_pages/syllabus.md` is the heart of the course. Its front matter holds the
  course information, the meeting days, the holidays, the grading breakdown,
  and the full day-by-day schedule with readings and deliverables. The site,
  the calendar file, and the Canvas shell are all built from it.
- `_pages/` also holds the activities, assignments, tutorials, and other pages
  that the syllabus links to.
- `_config.yml` holds the site settings, including the address the site is
  served from.
- `files/` holds downloads, starter code, and the generated calendar file.
- `TODO.md` lists open work on the course.
- Shared parts live in git submodules (see "Submodules" below).
- `.github/workflows/` holds the GitHub Actions that build and check the site.

The site is published from the `gh-pages` branch. Some of these repositories
have a different default branch (such as `main`), but `gh-pages` is always the
branch with the course content. Work on `gh-pages`.

## Step 1: Fork the repository

1. On GitHub, open this repository and click **Fork**.
2. Choose your account or organization as the owner.
3. Give the fork a name. A good pattern is `<School>-<Course>` for a course you
   will keep teaching, or `<School>-<Course>-<Term><Year>` (for example
   `Fall2027`) for one term.
4. **Uncheck "Copy the default branch only".** The content is on `gh-pages`,
   and that branch is not always the default. If you leave the box checked,
   your fork will be missing the site.
5. Click **Create fork**.

If you want a copy that is not linked to this repository as a fork (for
example, to make it private, or because you are copying your own repository),
create an empty repository instead and push a clone into it:

```bash
git clone --recurse-submodules -b gh-pages https://github.com/<original-owner>/<original-repo>.git my-course
cd my-course
git remote rename origin upstream
git remote add origin https://github.com/<you>/<your-repo>.git
git push -u origin gh-pages
```

Keeping the original as `upstream` lets you pull in its later changes (see
"Staying up to date" below).

## Step 2: Clone your fork with its submodules

```bash
git clone --recurse-submodules -b gh-pages https://github.com/<you>/<your-repo>.git
cd <your-repo>
```

If you already cloned without `--recurse-submodules`, fetch them now:

```bash
git submodule update --init --recursive
```

## Submodules

The shared layouts, styles, scripts, and exercises are separate repositories,
included as git submodules. They are listed in `.gitmodules`. Every course
repository has these four:

| Path | What it holds | Repository |
|------|---------------|------------|
| `_layouts` | Page templates | `Ursinus-Boilerplate-Layouts` |
| `assets` | Styles, scripts, and images | `Ursinus-Boilerplate-Assets` |
| `code` | Canvas, calendar, and repository scripts | `Ursinus-Boilerplate-Code` |
| `_pages/Exercises` | Shared programming exercises | `Ursinus-Exercises` |

Some courses add more submodules under `files/`, usually third-party teaching
materials. Each keeps its own license.

Useful commands:

```bash
# fetch every submodule at the commit this repository records
git submodule update --init --recursive

# move every submodule to the newest commit on its own branch
git submodule update --remote --merge
git add _layouts assets code _pages/Exercises
git commit -m "Update submodules"

# see which commit each submodule is on
git submodule status --recursive
```

You do not usually need to update them by hand. The **Reset and Sync
Submodules** workflow runs on every push to `gh-pages`, moves the four shared
submodules to their newest commits, and commits the new pointers for you. Pull
before you start new work so you have its commit.

If you want your own copy of a shared part (for example, to change the page
templates), fork that submodule's repository too, then point your course at it:

```bash
git config -f .gitmodules submodule._layouts.url https://github.com/<you>/<your-layouts-fork>.git
git submodule sync --recursive
git submodule update --init --remote _layouts
git add .gitmodules _layouts
git commit -m "Use my own layouts"
```

Use `https://` addresses in `.gitmodules` so GitHub Actions can fetch them.

## Step 3: Turn on Actions and Pages

A fork starts with Actions turned off, and Pages needs to know how to build.

1. Open the **Actions** tab of your fork and enable workflows.
2. Open **Settings**, then **Pages**. Under **Build and deployment**, set
   **Source** to **GitHub Actions**. The **Deploy GitHub Pages** workflow builds
   the site from `gh-pages`.
3. Open **Settings**, then **Actions**, then **General**. Under **Workflow
   permissions**, choose **Read and write permissions** and allow GitHub Actions
   to create and approve pull requests. The workflows commit the calendar file
   and submodule updates back to the branch, so they need write access.
4. Open **Settings**, then **Environments**, then **github-pages**. Make sure
   `gh-pages` is allowed to deploy there.

If you use the GitHub command line tool (`gh`) and are signed in with admin
rights on your fork, one script does steps 1, 3, and 4 for you:

```bash
bash code/repo/configure-course-repo.sh <you>/<your-repo> gh-pages
```

It uses your own `gh` sign-in and stores no tokens. You still set the Pages
source (step 2) once in the settings page.

## Step 4: Change `_config.yml`

Open `_config.yml` and change these keys:

| Key | Set it to | Example |
|-----|-----------|---------|
| `title` | The short course name shown in the header | `"CS101"` |
| `description` | The full course title | `"Introduction to Computing"` |
| `url` | Your GitHub Pages host | `https://<you>.github.io` |
| `baseurl` | A slash and your repository name | `"/<your-repo>"` |
| `raw_pages_url` | The raw address of your `_pages` folder on `gh-pages` | `"https://raw.githubusercontent.com/<you>/<your-repo>/gh-pages/_pages/"` |
| `lia_viewer_url` | The LiaScript viewer that renders the slide decks | leave as is (it points at the course LiaScript renderer, `https://www.billmongan.com/LiaScript/?`) |

Leave `plugins`, `theme`, `include`, and `relative_links` alone.

If you use a custom domain, set `url` to that domain instead (for example
`https://www.example.edu`). Your site address is then `url` followed by
`baseurl`.

## Step 5: Change the syllabus

Open `_pages/syllabus.md`. Everything between the two `---` lines at the top is
YAML front matter. Change it from top to bottom.

**Course information (`info:`)**

- `course_number`, `course_title`, `course_sections`, `credit_hours`,
  `course_prerequisites`, `course_description`.
- `course_homepage`: the full address of your site, ending in a slash, for
  example `"https://<you>.github.io/<your-repo>/"`. Every relative reading and
  deliverable link in the schedule is resolved against this address, both on
  the site and in Canvas. It must match `url` plus `baseurl` from
  `_config.yml`.
- `course_start_date` and `course_end_date`, written `"YYYY/MM/DD"`. Set
  `course_start_date` to the **Monday** of the first week of classes, even if
  the first class meets later that week, because the scheduled dates are
  counted from it.
- `class_meets_days`: set `isM` through `isU` to `true` on the days the class
  meets.
- `class_meets_locations`: the meeting times and rooms for each section.
- `midtermexam` and `finalexam`: dates, times, and rooms. A date of `"TBD"`
  hides that exam on the site and in the calendar. Keep the block and use
  `"TBD"` rather than deleting it.
- `ical`: the calendar file name, for example `files/CS101.ics`.
- Links you do not use (such as a help room or class notebook) can be removed.
- The late work, attendance and generative AI policies come from the shared
  syllabus layout. Set the numbers it uses with `late_penalty_per_period`,
  `late_penalty_period` and `deliverable_lock_days` (days after the due date
  that an assignment closes; without it, assignments close on the last class
  day).

**Term and holidays (`university:`)**

- `semester` and `academicyear`.
- The list of key dates for the term (add and drop deadlines, reading days,
  finals).
- `fallholidays` or `springholidays`: one `- date: "YYYY/MM/DD"` line for each
  day with no class.

**People and books**

- `instructors`: your name, contact details, office, and office hours.
- `textbooks`, `objectives`, `goals`, `grade_breakdown`, and `letter_grades`.

**The schedule (`schedule:`)**

Each entry is one class meeting:

```yaml
- week: "1"
  date: "0"
  title: "Topic for the day"
  link: "Activities/liascript-topic.md"
  liapage: true
  deliverables:
  - dtitle: "Assignment: First Program Handed Out"
    dlink: "Assignments/FirstProgram"
    points: "20"
  - dtitle: "Assignment: First Program Due"
    dlink: "Assignments/FirstProgram"
    points: "20"
    rubricpath: "_pages/Assignments/asmt-firstprogram.md"
    submission_types: written
  readings:
  - rtitle: "Textbook, Chapter 1"
  - rtitle: "A tutorial page"
    rlink: "Tutorials/SomeTutorial"
```

How the dates work:

- `week` counts from 0, starting with the week that begins on
  `course_start_date`.
- `date` counts the class meetings within that week from 0. With a
  Tuesday and Thursday class, `date: "0"` is Tuesday and `date: "1"` is
  Thursday.
- The scripts turn `week` and `date` into a calendar date using the start
  date and `class_meets_days`. To move a meeting, change its `week` or `date`;
  every due date on that row moves with it.
- `cdate: "YYYY/MM/DD"` pins one meeting to a specific date that is off the
  normal grid.
- The holiday dates under `university:` are removed from the repeating class
  meetings in the calendar file. The schedule does not skip them for you, so
  do not put a schedule entry on a holiday.

How the deliverables work:

- A deliverable whose title ends in **Due** becomes a Canvas assignment due at
  11:59 PM on that meeting's date. One that ends in **Handed Out** is listed
  on the site and in that day's Canvas module, but is not a separate
  assignment.
- Start each title with the assignment group, then a colon, for example
  `"Lab: Sorting Due"`. Canvas groups the assignments by that prefix.
- `points` is the point value.
- `rubricpath` points at the page whose front matter holds the rubric.
- `submission_types` can be `written`, `presentation`, `zip`, `onpaper`, or
  `noupload`. Leave it out to allow any upload.
- `group: true` makes it a group assignment in Canvas.

After you push, the **Update ical** workflow rebuilds the calendar file named
in `ical` from the syllabus and commits it.

## Step 6: Sweep for the old address

Slide decks in `_pages/Activities/` are read straight from GitHub by the
LiaScript viewer, so Jekyll never rewrites the links inside them. They name the
original repository in full. Replace the old owner and repository name
everywhere they appear:

```bash
grep -rln "<original-owner>/<original-repo>" _pages | xargs sed -i "s|<original-owner>/<original-repo>|<you>/<your-repo>|g"
grep -rn "<original-repo>" _pages _config.yml
```

The second command should print nothing you still need to change. Also check
for the original site's custom domain, if it had one.

Then edit `README.md` (if there is one) with your course name and site address,
and replace or clear `TODO.md` with your own list.

## Step 7: Build the site on your computer (optional)

You need Ruby and Bundler.

```bash
bundle install
bundle exec jekyll serve
```

Open the address it prints (it ends in your `baseurl`). The build reads
repository details from GitHub, so set a GitHub token in the
`JEKYLL_GITHUB_TOKEN` environment variable first, or the build may stop with an
error. Use a token with read access only, and never commit it.

## Step 8: Publish

```bash
git add -A
git commit -m "Set up the course for my term"
git push origin gh-pages
```

Then watch the **Actions** tab. These workflows run on a push to `gh-pages`:

| Workflow | What it does |
|----------|--------------|
| Deploy GitHub Pages | Builds the site with Jekyll and publishes it. |
| Site Checks | Checks the pages for missing layouts and stray template code. On pull requests and other branches it also fails on Jekyll warnings. |
| Reset and Sync Submodules | Moves the shared submodules to their newest commits and commits the pointers. |
| Update ical | Rebuilds the calendar file when the syllabus changes. |
| code-viz | Builds the step-through code viewers when pages or code change. |

When **Deploy GitHub Pages** finishes, your site is live at your `url` plus
`baseurl`.

## Step 9: Set up Canvas (optional)

The scripts in `code/course/` build a Canvas course from the syllabus. They
are written for Python 3. Install what they use:

```bash
pip install canvasapi python-frontmatter pytz pyyaml python-dateutil requests
```

**Before you start**

- The Canvas address is set by `API_URL` near the top of
  `code/course/ursinus_canvas.py`, and by `DEFAULT_API_URL` in
  `code/course/ursinus_inline_changes/ursinus_canvas_inline_changes.py`
  (which also takes `--api-url`). Both default to the original school's Canvas.
  If your school uses a different Canvas address, change them in your own fork
  of the `code` submodule (see "Submodules" above).
- Create an API access token in Canvas under **Account**, then **Settings**,
  then **New Access Token**. Treat it like a password. Put it in the
  `CANVAS_API_KEY` environment variable for the session; do not type it on the
  command line, and never commit it or paste it into a file in the repository.
- Find your Canvas user id at `<your Canvas address>/api/v1/users/self` (the
  `id` field).
- Find the course id in the course's Canvas address: it is the number after
  `/courses/`. Make sure it is the shell for the right term; old shells often
  share a course code.

**First deploy into an empty shell**

`ursinus_canvas.py` builds the whole shell from the syllabus: modules for each
class meeting, assignments with due dates and rubrics, assignment groups and
weights, discussions, office hours, and the class calendar. By default it
**deletes and re-creates** what it manages, so run it on a new, empty shell.

```bash
read -rs CANVAS_API_KEY && export CANVAS_API_KEY   # paste the token; it is not shown
python code/course/ursinus_canvas.py \
  -c <course id> \
  -u <your Canvas user id> \
  -m _pages/syllabus.md \
  -w https://<you>.github.io/<your-repo>/
```

Leave out `-c` to choose from a list of your courses. Other options:

| Option | Effect |
|--------|--------|
| `-k`, `--nodeletes` | Do not delete anything already in the shell |
| `-s`, `--noassignments` | Leave assignments alone (still arranges modules) |
| `-d`, `--nodiscussions` | Leave discussions alone |
| `-o`, `--noofficehours` | Leave office hours alone |
| `-l`, `--nolecturecalendar` | Do not add class meetings to the calendar |
| `-t`, `--timezone` | Time zone, for example `America/Chicago` |
| `-e`, `--duetime` | Due times in UTC for standard and daylight time, for example `"T045959Z\|T035959Z"` for 11:59 PM Eastern |
| `--group-set NAME` | Canvas group set for `group: true` assignments |

Run `python code/course/ursinus_canvas.py -h` for the full list.

**Changes once the course is running**

Once students have submitted work, do not re-run the full deploy. Use the
inline change script instead. It compares the syllabus with the live shell,
shows exactly what it would change, and writes nothing until you pass
`--apply`:

```bash
S=code/course/ursinus_inline_changes/ursinus_canvas_inline_changes.py

# 1. write a change list by comparing the repository with the live shell
python $S --generate -c <course id> > changes.yaml

# 2. read changes.yaml and delete any line you do not want

# 3. check the file offline (does not contact Canvas)
python $S --check -c <course id> --file changes.yaml

# 4. dry run: prints what would happen, changes nothing
python $S -c <course id> --file changes.yaml

# 5. apply
python $S -c <course id> --file changes.yaml --apply
```

When a due date moves, the script also moves the assignment's module item to
the module for the new date. Run `python $S -h` for every option, and read the
top of the script for the full list of change types.

Two narrower tools are also in `code/course/`:

- `canvas_sync_rubrics.py -m _pages/syllabus.md -c <course id>` replaces
  rubrics from the repository. It is a dry run unless you add `--apply`.
- `syllabus2ical.py _pages/syllabus.md` rebuilds the calendar file locally,
  the same way the **Update ical** workflow does.

Assignment group sets and student groups are covered in `code/README.md`.

## Teaching it again: one repository per term

The original course keeps one long-lived repository for the course (the
parent, for example `School-CS101`) and a new repository for each term (the
child, for example `School-CS101-Fall2027`). The parent always holds the most
recent version of the course. You can use the same pattern.

**Start a term from the parent**

You cannot fork your own repository, so create the term repository empty on
GitHub, then:

```bash
git clone --recurse-submodules -b gh-pages https://github.com/<you>/School-CS101.git School-CS101-Fall2027
cd School-CS101-Fall2027
git remote rename origin upstream
git remote add origin https://github.com/<you>/School-CS101-Fall2027.git
git submodule update --init --recursive
```

Now `origin` is the term repository and `upstream` is the parent. Make the
term changes from Steps 4 to 6: `baseurl` and `raw_pages_url` in
`_config.yml`, `course_homepage` and the dates in the syllabus, and the deck
links. Then push and turn on Actions and Pages as in Steps 3 and 8:

```bash
git commit -am "Set up Fall 2027"
git push -u origin gh-pages
bash code/repo/configure-course-repo.sh <you>/School-CS101-Fall2027 gh-pages
```

**Send the term back to the parent**

At the end of the term (or whenever you want the parent to have your changes),
push the term repository's `gh-pages` to the parent's `gh-pages`:

```bash
git pull origin gh-pages
git submodule update --init --recursive
git push upstream gh-pages
```

If the push is refused because the parent has commits you do not have, merge
them first and push again. Never force the push:

```bash
git fetch upstream
git merge upstream/gh-pages
git push upstream gh-pages
```

The parent then carries the latest term's addresses, which is expected; the
next term repository changes them again.

## Staying up to date with the original

To bring in later improvements from the repository you forked:

```bash
git remote add upstream https://github.com/<original-owner>/<original-repo>.git   # once
git fetch upstream
git merge upstream/gh-pages
```

Expect conflicts in `_config.yml` and `_pages/syllabus.md`, where your settings
differ. Keep your own values there. On GitHub you can also use **Sync fork** on
your fork's `gh-pages` branch.

## The TODO file

`TODO.md` at the root is a checklist of open work on the course:

```markdown
- [ ] Add a lab on recursion
```

Add a line when you notice something to fix. Remove it, or check it off, in
the same commit as the change that finishes it.

## Checklist

- [ ] Forked with all branches, or cloned and pushed `gh-pages`
- [ ] Submodules fetched
- [ ] Actions enabled, Pages source set to GitHub Actions, workflows have write access
- [ ] `_config.yml`: `title`, `description`, `url`, `baseurl`, `raw_pages_url`
- [ ] `_pages/syllabus.md`: course information, `course_homepage`, start and end dates, meeting days, holidays, instructors, schedule
- [ ] Old repository name replaced in the slide decks
- [ ] `README.md` and `TODO.md` updated
- [ ] Pushed to `gh-pages`, workflows green, site loads
- [ ] Canvas: token in `CANVAS_API_KEY`, course id checked, first deploy on an empty shell

## License

The course materials are licensed as stated in the `LICENSE` file, if present,
or in the README. Third-party submodules keep their own licenses. Keep the
attribution when you reuse the materials.
