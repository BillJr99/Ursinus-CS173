<!--
author:   William Mongan
language: en
narrator: US English Male

comment: Render with https://www.billmongan.com/LiaScript/?https://raw.githubusercontent.com/BillJr99/Ursinus-CS173/gh-pages/_pages/Activities/liascript-containers.md

link:   https://cdn.jsdelivr.net/gh/BillJr99/Ursinus-Boilerplate-Assets@main/css/liascript-custom.css?v=2025-08-23-4
        https://fonts.googleapis.com/css2?family=Lexend+Deca&display=swap

-->

# Lab 2 Walk-Through: Docker and the Course Container

By the end of this lab you will have Docker on your machine, one course image that holds every tool the course uses, and a small script that starts a container on any project folder. You will run Rust and Python inside that container, and you will see why the container can be thrown away without losing your work.

**What you will be able to do**

- Install Docker on macOS, Windows, or Linux.
- Run a first container with `--rm`.
- Explain the difference between an image and a container.
- Build the course image from a `Dockerfile`.
- Start the container on a project folder and run `cargo` and `python3` inside it.
- Explain what survives the container and what does not.
- Open the same image in a Codespace.

**How to follow along.** Open a terminal beside this page and type every command yourself. On macOS or Linux, use the Terminal app. On Windows, install Ubuntu on WSL2 and use the Ubuntu terminal. A line that starts with `$` is a command: type everything after the `$`. The lines under it are what the computer prints back, and yours may differ in small ways, like your username. If Docker cannot be installed on your machine at all, open a Codespace on your repository and follow along there; every command works the same.

> This walk-through gives you every command. Later labs will assume the container is already running.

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
cs173:latest         70e0df6f6775   2.39GB   620MB
hello-world:latest   8c1bdbe92e92   25.9kB   9.49kB
```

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
| `rustup component add rustfmt clippy` | Add the Rust formatter and linter. |
| `useradd ... student` | Make a regular user, so the container does not run as root. |
| `USER student` | Become that user. |
| `WORKDIR /work` | Start in `/work`. |
| `CMD ["bash"]` | Default to a shell when no command is given. |

Now make `.devcontainer/devcontainer.json`, which tells a Codespace to build this same image:

```json
{
  "name": "CS173 Course Container",
  "build": {
    "dockerfile": "Dockerfile",
    "context": "."
  },
  "workspaceMount": "source=${localWorkspaceFolder},target=/work,type=bind",
  "workspaceFolder": "/work",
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
cs173        latest    70e0df6f6775   2 minutes ago    1.2GB
hello-world  latest    d2c94e258d3c   3 months ago     13.3kB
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
$ docker run --rm -v "$PWD":/work -w /work cs173 sh -c 'rustc --version; cargo --version; python3 --version; pytest --version; rustfmt --version; cargo clippy --version; gdb --version | head -1; vim --version | head -1'
rustc 1.101.0 (4fe83d837 2026-12-22)
cargo 1.101.0 (6b5fa4792 2026-12-16)
Python 3.11.2
pytest 7.2.1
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

# Part 6: Run a Project Folder

## Do

The course container should see one project folder and nothing else. You share the folder with `-v "$PWD":/work` and start in it with `-w /work`.

Make a Rust project from inside the container. From the repository root:

```bash
$ cd ~/cs173-labs
$ docker run --rm -v "$PWD":/work -w /work cs173 cargo new hello
```

Open `hello/src/main.rs` in `vim` on your host and change the message so that it greets you by name. Then run it:

```bash
$ cd hello
$ docker run --rm -v "$PWD":/work -w /work cs173 cargo run
   Compiling hello v0.1.0 (/work)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
     Running `target/debug/hello`
Hello, Ada!
```

**What you should see:** `Hello, Ada!`, or your own name. The `target/` folder appears inside `hello/`, because `/work` is the folder on your disk.

Which flag shares your folder with the container?

[( )] `-w /work`
[( )] `--rm`
[(X)] `-v "$PWD":/work`

# Part 7: Rust in the Container

## Do

Run the tests of any Rust project the same way. From the project folder:

```bash
$ docker run --rm -v "$PWD":/work -w /work cs173 cargo test
```

The formatter and linter are in the image too:

```bash
$ docker run --rm -v "$PWD":/work -w /work cs173 cargo fmt
$ docker run --rm -v "$PWD":/work -w /work cs173 cargo clippy
```

You never install `rustc`, `cargo`, `rustfmt`, or `clippy` on your laptop. The image holds them, and every student's image is the same.

# Part 8: Python in the Container

## Do

Make `py/hello.py` that prints a line greeting you by name, and `py/total.py` that prints the sum of the whole numbers from 1 to 100. Then run them in the container:

```bash
$ cd ~/cs173-labs/py
$ docker run --rm -v "$PWD":/work -w /work cs173 python3 hello.py
Hello, Ada!
$ docker run --rm -v "$PWD":/work -w /work cs173 python3 total.py
5050
```

**What you should see:** your greeting, then `5050`.

`pytest` is in the image, so later labs run their Python tests the same way:

```bash
$ docker run --rm -v "$PWD":/work -w /work cs173 python3 -m pytest -q
```

# Part 9: What Stays and What Does Not

## Do

A container has its own file system. Only the folder you share with `-v` is your disk. Prove it. From `py/`, write a file into the shared folder and install a small package into the container:

```bash
$ cd ~/cs173-labs/py
$ docker run --rm -v "$PWD":/work -w /work cs173 sh -c 'echo sticky > sticky.txt; python3 -m venv /tmp/venv && /tmp/venv/bin/pip install --quiet cowsay && /tmp/venv/bin/cowsay -t moo'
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
$ docker run --rm -v "$PWD":/work -w /work cs173 sh -c 'ls /tmp/venv'
ls: cannot access '/tmp/venv': No such file or directory
```

**What you should see:** `sticky.txt` is still on your disk, and `/tmp/venv` is gone. The file was in the shared folder. The package was installed in the container's own file system, which was deleted with the container.

## Discuss

**In your README, explain this in your own words:** which of your files survive the container, and which do not? Use the demo as your evidence.

# Part 10: The run Script

## Do

Typing that long command every time is tedious. Put it in a script named `run` at the root of your repository:

```sh
#!/bin/sh
tty=
if [ -t 0 ]; then tty=-it; fi
if [ "$(uname -s)" = "Linux" ]; then
  exec docker run --rm $tty --user "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD":/work -w /work cs173 "$@"
fi
exec docker run --rm $tty -e HOME=/tmp -v "$PWD":/work -w /work cs173 "$@"
```

Make it executable:

```bash
$ chmod +x run
```

Now run it from a project folder. The script shares whatever folder you are in, so you do not type the `-v` and `-w` flags again:

```bash
$ cd ~/cs173-labs/hello
$ ../run cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/hello`
Hello, Ada!
```

On Windows PowerShell, use `run.ps1` instead:

```powershell
docker run --rm -it -v "${PWD}:/work" -w /work cs173 @args
```

The `--user "$(id -u):$(id -g)"` line is for Linux. It makes the container run as you, so files it writes in the shared folder belong to you and not to the container's `student` user. On macOS and Windows, Docker Desktop handles ownership, so the script leaves that flag out.

# Part 11: Open the Same Image in a Codespace

## Do

A Codespace is a Linux machine in your browser. It builds the same `.devcontainer/Dockerfile`, so you do not install anything.

1. Open your repository on GitHub.
2. Click **Code**, then the **Codespaces** tab, then **Create codespace on main**.
3. Wait for it to build. Open a terminal in the Codespace.
4. Check the tools:

```bash
$ rustc --version
$ cargo --version
$ python3 --version
$ pytest --version
```

**What you should see:** a version line for each command. The Codespace shares your repository, so the files are the same ones you push.

If your laptop cannot run Docker at all, the Codespace is your backup for the whole course.

# Part 12: Check Your Work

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
- `git log --oneline` shows your commits for the `.devcontainer` files, the scripts, and the two programs.

Then answer the five questions in the lab page in your `README.md`, and submit your repository's address.

## Common errors

| Message | What it means |
|-|-|
| `docker: command not found` in a Codespace | The Codespace is still building. Wait for the build to finish and reopen the terminal. |
| `Cannot connect to the Docker daemon` | Docker Desktop is not running. Start it and wait for the whale icon. |
| `no space left on device` | The image and build cache filled the disk. Run `docker system prune -a` and rebuild. |
| `permission denied` writing in `/work` on Linux | The container is not running as you. Use the `run` script, which passes `--user "$(id -u):$(id -g)"`. |
| `ls: cannot access '/work/Cargo.toml': No such file or directory` | You started the container from the wrong folder. Run it from the project folder, or use the `run` script there. |
