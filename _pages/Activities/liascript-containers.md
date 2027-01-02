<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-containers.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->

# Lab 2 Walk-Through: Docker and the Course Container

By the end of this lab you will have Docker on your machine, one course image that holds every tool the course uses, and a small script that runs the container from any folder in your repository. You will run Rust and Python inside that container, and you will see why the container can be thrown away without losing your work.

**What you will be able to do**

- Install Docker on macOS, Windows, or Linux.
- Run a first container with `--rm`.
- Explain the difference between an image and a container.
- Build the course image from a `Dockerfile`.
- Run `cargo` and `python3` inside the container from any folder in your repository.
- Explain what survives the container and what does not.
- Open the same image in a Codespace.

**How to follow along.** Open a terminal beside this page and type every command yourself. On macOS or Linux, use the Terminal app. On Windows, install Ubuntu on WSL2 and use the Ubuntu terminal. A line that starts with `$` is a command: type everything after the `$`. The lines under it are what the computer prints back, and yours may differ in small ways, like your username. If Docker cannot be installed on your machine at all, open a Codespace on your repository: a Codespace created before you push `.devcontainer` uses GitHub's default image and has Docker, and a Codespace built from the course `.devcontainer/Dockerfile` is the course container itself, so the `run` script runs the command directly.

> This walk-through gives you every command. Later labs will assume the image is built.

# Part 1: Install Docker

## Do

Install Docker for your machine:

- **macOS:** download [Docker Desktop](https://www.docker.com/products/docker-desktop/) and drag it into Applications.
- **Windows:** first install Ubuntu on WSL2, then install Docker Desktop. Open **PowerShell as Administrator** and run `wsl --install -d Ubuntu`. Reboot if it asks, then set the UNIX username and password it prompts for. Then install Docker Desktop and turn on **Settings -> General -> Use the WSL 2 based engine** and **Settings -> Resources -> WSL Integration -> Ubuntu**.
- **Linux:** follow the [Docker Engine install steps](https://docs.docker.com/engine/install/) for your distribution, then add yourself to the `docker` group and log out and back in.

Start Docker and check it:

```bash
$ docker --version
Docker version 29.1.3, build 29.1.3-0ubuntu4.1
```

The version number will differ. What matters is that the command prints a version instead of `command not found`.

## Common errors

| Message | What it means |
|-|-|
| `docker: command not found` | Docker is not installed, or the terminal was opened before the install finished. Close it and open a new one. |
| `Cannot connect to the Docker daemon` | Docker is installed but not running. Start Docker Desktop, or run `sudo systemctl start docker` on Linux. |
| `permission denied` on Linux | Your user is not in the `docker` group. Run `sudo usermod -aG docker $USER`, then log out and back in. |
| `docker` works in Docker Desktop but not in Ubuntu | The WSL Integration toggle for Ubuntu is off. Turn it on under Settings -> Resources -> WSL Integration and apply. |

# Part 2: hello-world and --rm

## Do

Run the smallest container there is:

```bash
$ docker run --rm hello-world
Unable to find image 'hello-world:latest' locally
latest: Pulling from library/hello-world
...
Hello from Docker!
This message shows that your installation appears to be working correctly.
```

The first line tells you that Docker had to download the *image* named `hello-world`. The second batch of lines is Docker pulling it. Then the container runs and prints the greeting.

**What you should see:** the `Hello from Docker!` line. If you see it, Docker works.

Now run it again:

```bash
$ docker run --rm hello-world
Hello from Docker!
This message shows that your installation appears to be working correctly.
```

The second run is instant, because the image is already on your machine. The `--rm` flag deletes the container when it exits. Without it, every run would leave a stopped container behind, and they would pile up.

What does `--rm` do?

[( )] It deletes the image after the run.
[(X)] It deletes the container after the run.
[( )] It removes the container while it is still running.

# Part 3: Images and Containers

## Discuss

An *image* is a recipe: a file system and a command to run. A *container* is one running copy of an image. You can start many containers from one image, and each one is separate. Why do you think we throw the container away but keep the image?

## Do

List your images:

```bash
$ docker images
REPOSITORY   TAG       IMAGE ID       CREATED        SIZE
hello-world  latest    8c1bdbe92e92   3 months ago   25.9kB
```

Only `hello-world` is there so far. The course image gets added in Part 5.

List your containers, including stopped ones:

```bash
$ docker ps -a
CONTAINER ID   IMAGE     COMMAND   CREATED   STATUS    PORTS     NAMES
```

The list is empty, because `--rm` removed the container. Leave a container behind once, so you can see the difference:

```bash
$ docker run hello-world
$ docker ps -a
CONTAINER ID   IMAGE         COMMAND   CREATED         STATUS                     PORTS     NAMES
2b1b2b1b2b1b   hello-world   "/hello"  2 minutes ago   Exited (0) 2 minutes ago             quirky_meitner
```

Remove it by the name Docker gave it:

```bash
$ docker rm quirky_meitner
```

Using `--rm` means you rarely have to clean up by hand.

# Part 4: The Course Dockerfile

## Discuss

A `Dockerfile` is a recipe you keep in your repository, so the environment is a file rather than a machine. When a tool changes, you change the file and rebuild, and every student gets the same tools. What is the advantage over a list of install commands in a lab page?

## Do

In your `cs173-labs` repository, make a folder named `.devcontainer` and put this file in it as `Dockerfile`:

```dockerfile
FROM rust:1-bookworm

RUN apt-get update && apt-get install -y --no-install-recommends \
        python3 \
        python3-pip \
        python3-venv \
        python3-pytest \
        gdb \
        vim \
    && rm -rf /var/lib/apt/lists/*

RUN pip3 install --no-cache-dir --break-system-packages \
        ruff==0.14.9 \
        numpy==2.3.4 \
        matplotlib==3.10.7

RUN rustup component add rustfmt clippy

RUN useradd --create-home --shell /bin/bash student
USER student
WORKDIR /work
CMD ["bash"]
```

Read it one piece at a time:

| Line | What it does |
|-|-|
| `FROM rust:1-bookworm` | Start from a Linux system that already has Rust. |
| `apt-get install ...` | Add Python, pytest, gdb, and vim. |
| `pip3 install ...` | Add ruff, numpy, and matplotlib, each pinned to the version every student gets. |
| `rustup component add rustfmt clippy` | Add the Rust formatter and linter. |
| `useradd ... student` | Make a regular user, so the container does not run as root. |
| `USER student` | Become that user. |
| `WORKDIR /work` | Start in `/work`. |
| `CMD ["bash"]` | Default to a shell when no command is given. |

> A `pip install` you run inside a container is gone when the container exits, because `--rm` deletes the container's file system. The three pinned packages are in the image, so you never install them.

Now make `.devcontainer/devcontainer.json`, which tells a Codespace to build this same image:

```json
{
  "name": "CS173 Course Container",
  "build": {
    "dockerfile": "Dockerfile",
    "context": "."
  },
  "remoteUser": "student"
}
```

# Part 5: Build the Course Image

## Do

From the root of your repository, build the image and name it `cs173`:

```bash
$ cd ~/cs173-labs
$ docker build -t cs173 .devcontainer
```

The first build downloads the base image and the packages, so it takes a few minutes. Later builds are fast. When it finishes, check that the image is there:

```bash
$ docker images
REPOSITORY   TAG       IMAGE ID       CREATED          SIZE
cs173        latest    b4c59c1813b8   2 minutes ago    2.67GB
hello-world  latest    8c1bdbe92e92   3 months ago     25.9kB
```

**What you should see:** a row for `cs173`. The size will differ.

Now check the tools inside it. Run a container from the image and ask each tool for its version:

```bash
$ cd ~/cs173-labs
$ docker run --rm -v "$PWD":/work -w /work cs173 rustc --version
rustc 1.101.0 (4fe83d837 2026-12-22)
```

Ask every tool for its version, so you know they are all there:

```bash
$ docker run --rm -v "$PWD":/work -w /work cs173 sh -c 'rustc --version; cargo --version; python3 --version; pytest --version; ruff --version; python3 -c "import numpy, matplotlib; print(numpy.__version__, matplotlib.__version__)"; rustfmt --version; cargo clippy --version; gdb --version | head -1; vim --version | head -1'
rustc 1.101.0 (4fe83d837 2026-12-22)
cargo 1.101.0 (6b5fa4792 2026-12-16)
Python 3.11.2
pytest 7.2.1
ruff 0.14.9
2.3.4 3.10.7
rustfmt 1.12.0-stable (4fe83d837d 2026-12-22)
clippy 0.1.101 (4fe83d837d 2026-12-22)
GNU gdb (Debian 13.1-3) 13.1
VIM - Vi IMproved 9.0 (2022 Jun 28, compiled Feb 16 2025 05:23:41)
```

The versions will differ from the ones above. What matters is that every command prints a version and none says `command not found`.

Which command runs a container from an image?

[( )] `docker build`
[(X)] `docker run`
[( )] `docker images`

# Part 6: The run Script

## Do

Typing that long command every time is tedious, and it only works from one folder. Put a script named `run` at the root of your repository. It shares the whole repository and starts in whatever folder you are in:

```sh
#!/bin/sh
# Run the CS173 course container on the current folder.
self=$0
case $self in
  */*) ;;
  *) self=$(command -v -- "$self" || printf '%s' "$self") ;;
esac
root=$(CDPATH= cd -- "$(dirname -- "$self")" && pwd) || exit 1
case "$PWD" in
  "$root"|"$root"/*) ;;
  *) echo "run: $PWD is outside the repository at $root" >&2; exit 1 ;;
esac
rel=${PWD#"$root"}
tty=
if [ -t 0 ]; then tty=-it; fi
if command -v docker >/dev/null 2>&1; then
  if [ "$(uname -s)" = "Linux" ]; then
    exec docker run --rm $tty --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$root":/work -w "/work$rel" cs173 "$@"
  fi
  exec docker run --rm $tty -e HOME=/tmp -v "$root":/work -w "/work$rel" cs173 "$@"
fi
exec "$@"
```

Read it one piece at a time:

| Line | What it does |
|-|-|
| `root=...` | Find the repository root from the folder the script lives in. |
| `case "$PWD" ...` | Refuse to run outside the repository, with a clear message. |
| `rel=${PWD#"$root"}` | The current folder relative to the root, such as `/functions`. |
| `tty=-it` | Give the container a terminal when you have one. |
| `command -v docker` | If Docker is on the machine, run the container. |
| `-v "$root":/work -w "/work$rel"` | Share the whole repository at `/work` and start in the current folder. |
| `exec "$@"` | If there is no Docker (a Codespace built from the course image), run the command directly. |

Make it executable:

```bash
$ chmod +x run
```

**Why share the repository, not the folder?** Because `cargo new` looks for a `.git` folder above the new project. If only the project folder is shared, `cargo` sees no repository and makes a second, nested one. Try it and see:

```bash
$ cd ~/cs173-labs
$ mkdir -p functions
$ cd functions
$ run cargo new grades
 Creating binary (application) `grades` package
$ ls -a grades
.
..
Cargo.toml
src
```

There is no `grades/.git`: `cargo` found the repository's `.git` at `/work` and put the project inside it. If you share only `functions/`, you would get a `functions/grades/.git`, and `git add` from the repository root would not see the project.

Now put the repository root on your `PATH`, so `run` works at any depth:

```bash
$ cd ~/cs173-labs
$ echo "export PATH=\"$PWD:$PATH\"" >> ~/.bashrc
$ echo "export PATH=\"$PWD:$PATH\"" >> ~/.zshrc
$ exec "$SHELL"
$ cd functions/grades
$ run cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.73s
     Running `target/debug/grades`
Hello, world!
```

The `--user "$(id -u):$(id -g)"` line is for Linux. It makes the container run as you, so files it writes in the repository belong to you and not to the container's `student` user. On macOS and Windows, Docker Desktop handles ownership, so the script leaves that flag out.

# Part 7: Rust in the Container

## Do

Make a Rust project from anywhere in the repository:

```bash
$ cd ~/cs173-labs
$ run cargo new hello
```

Open `hello/src/main.rs` in `vim` on your host and change the message so that it greets you by name. Then run it:

```bash
$ cd hello
$ run cargo run
   Compiling hello v0.1.0 (/work)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
     Running `target/debug/hello`
Hello, Ada!
```

**What you should see:** `Hello, Ada!`, or your own name. The `target/` folder appears inside `hello/`, because `/work` is the repository on your disk.

Run the tests, the formatter, and the linter the same way:

```bash
$ run cargo test
$ run cargo fmt
$ run cargo clippy
```

You never install `rustc`, `cargo`, `rustfmt`, or `clippy` on your laptop. The image holds them, and every student's image is the same.

# Part 8: Python in the Container

## Do

Make `py/hello.py` that prints a line greeting you by name, and `py/total.py` that prints the sum of the whole numbers from 1 to 100. Then run them:

```bash
$ cd ~/cs173-labs/py
$ run python3 hello.py
Hello, Ada!
$ run python3 total.py
5050
```

**What you should see:** your greeting, then `5050`.

`pytest`, `ruff`, `numpy`, and `matplotlib` are in the image too. To run the Python tests of any project:

```bash
$ run python3 -m pytest -q
```

`matplotlib` draws to a file, not a window, with the `Agg` setting. You saw this in the Python walk-through: set `matplotlib.use("Agg")` and call `plt.savefig("plot.png")`. A window cannot open inside a container.

# Part 9: What Stays and What Does Not

## Do

A container has its own file system. Only the repository you share with `-v` is your disk. Prove it. From `py/`, write a file into the repository and install a small package into the container:

```bash
$ cd ~/cs173-labs/py
$ run sh -c 'echo sticky > sticky.txt; python3 -m venv /tmp/venv && /tmp/venv/bin/pip install --quiet cowsay && /tmp/venv/bin/cowsay -t moo'
  ___
| moo |
  ===
   \
    \
      ^__^
      (oo)\_______
      (__)\       )\/\
          ||----w |
          ||     ||
```

Look at the file on your host:

```bash
$ cat sticky.txt
sticky
```

Now start a new container and look for the installed package:

```bash
$ run sh -c 'ls /tmp/venv'
ls: cannot access '/tmp/venv': No such file or directory
```

Delete the file you wrote, so it does not end up in your repository:

```bash
$ rm sticky.txt
```

**What you should see:** `sticky.txt` is still on your disk, and `/tmp/venv` is gone. The file was in the repository, which is the shared folder. The package was installed in the container's own file system, which was deleted with the container.

## Discuss

**In your README, explain this in your own words:** which of your files survive the container, and which do not? Use the demo as your evidence.

# Part 10: Open the Same Image in a Codespace

## Do

A Codespace is a Linux machine in your browser. There are two cases, and they are not the same:

- **A Codespace created before you push `.devcontainer`** uses GitHub's default image. It has Docker, so the `docker` commands above work there.
- **A Codespace built from your `.devcontainer/Dockerfile`** is the course container. There is no Docker inside it, because you are already inside the container. Type the command alone, or use `run`, which sees that Docker is missing and runs the command directly.

To open the course container:

1. Push `.devcontainer` to your repository.
2. Open your repository on GitHub.
3. Click **Code**, then the **Codespaces** tab, then **Create codespace on main**.
4. Wait for it to build. Open a terminal in the Codespace.
5. Check the tools:

```bash
$ rustc --version
$ cargo --version
$ python3 --version
$ pytest --version
$ ruff --version
```

**What you should see:** a version line for each command. Paste these versions in your README beside the versions from your own image.

If your laptop cannot run Docker at all, the course-container Codespace is your backup for the whole course: `run cargo run` runs `cargo run` directly.

# Part 11: Check Your Work

## Do

Run these and read each answer:

```bash
$ cd ~/cs173-labs
$ docker images
$ git status
$ git log --oneline
```

- `docker images` shows `cs173`.
- `git status` says there is nothing to commit.
- `git log --oneline` shows your commits for the `.devcontainer` files, `run`, and the two programs.

Then fill in the **Container proof** section of your `README.md` (the versions from your image and from the Codespace), answer the five questions in the lab page, and submit your repository's address.

## Common errors

| Message | What it means |
|-|-|
| `docker: command not found` on your laptop | Docker is not installed, or the terminal was opened before the install finished. Close it and open a new one. |
| `docker: command not found` in a Codespace | The Codespace was built from the course Dockerfile, so it is the course container. Use `run <command>` or type the command alone. |
| `Cannot connect to the Docker daemon` | Docker Desktop is not running. Start it and wait for the whale icon. |
| `run: ... is outside the repository` | You ran `run` from a folder that is not inside your repository. Run it from the repository, or from a project folder inside it. |
| `no space left on device` | The image and the build cache filled the disk. Run `docker builder prune`, then `docker image prune`, then rebuild. |
| `permission denied` writing in `/work` on Linux | The container is not running as you. Use the `run` script, which passes `--user "$(id -u):$(id -g)"`. |
| `ls: cannot access '/work/Cargo.toml': No such file or directory` | The container did not start in the folder you expected. Use the `run` script from the project folder. |
