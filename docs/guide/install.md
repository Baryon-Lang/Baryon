# Install Baryon

This page installs `baryon`, the one program that checks, builds, runs and tests Baryon code, and
runs a first program to prove the install works. It takes about five minutes. Pick the section
for your machine and follow its steps in order:

| Your machine | Section |
| --- | --- |
| A Mac with Apple silicon (M1 or later), macOS 13.5 or newer | [macOS](#macos) |
| Linux on x86_64 with glibc 2.34 or newer (Ubuntu 22.04, Debian 12, Fedora 37, Red Hat Enterprise Linux 9 with its relatives AlmaLinux and Rocky Linux, and later) | [Linux](#linux) |
| Anything else, such as an Intel Mac, Linux on an ARM processor or Alpine Linux, or to follow the `main` branch | [Build from source](#build-from-source) |

Windows is not supported yet; roadmap item R.4 tracks it. The release is tested on Ubuntu 22.04
and macOS 15, and the example programs of 0.5.0 also ran on Debian 12, Fedora 41 and AlmaLinux 9. No
Mac older than macOS 15 has run it yet; if yours does or does not, please say so in an [issue](https://github.com/Baryon-Lang/Baryon/issues).

Every section installs two things: `baryon` itself, and `clang` 15 or newer, which `baryon` uses
to optimize and link the programs it builds.

## macOS

1. Open the Terminal app (**Applications > Utilities > Terminal**). Type every command below
   into this one window: steps 3 and 4 use names that step 3 sets.

2. Install Apple's Command Line Tools, which provide `clang`:

   ```sh
   xcode-select --install
   ```

   A window asks you to confirm; the download takes a few minutes. If the command answers that
   the tools are already installed, go on. Then check the version:

   ```sh
   clang --version
   ```

   The first line must say `Apple clang version 15` or a higher number.

3. Download the release and its checksum, and check the download:

   ```sh
   cd ~
   version=1.0.0
   name=baryon-$version-aarch64-apple-darwin
   curl -LO https://github.com/Baryon-Lang/Baryon/releases/download/v$version/$name.tar.gz
   curl -LO https://github.com/Baryon-Lang/Baryon/releases/download/v$version/$name.tar.gz.sha256
   shasum -a 256 -c $name.tar.gz.sha256
   ```

   The last command prints `baryon-1.0.0-aarch64-apple-darwin.tar.gz: OK`. If it prints
   `FAILED`, the download is damaged: run the two `curl` lines again.

4. Unpack it and move it to `~/.local/baryon`:

   ```sh
   tar -xzf $name.tar.gz
   mkdir -p ~/.local
   mv $name ~/.local/baryon
   ```

5. Tell the shell where `baryon` is, now and in every new terminal:

   ```sh
   echo 'export PATH="$HOME/.local/baryon:$PATH"' >> ~/.zshrc
   source ~/.zshrc
   ```

6. Check the install:

   ```sh
   baryon --version
   ```

   It prints `baryon 1.0.0`. Go on to [Run a first program](#run-a-first-program).

## Linux

1. Open a terminal. Type every command below into this one window: steps 3 and 4 use names that
   step 3 sets.

2. Install `clang` and `curl` with your distribution's package manager:

   | Distribution | Command |
   | --- | --- |
   | Ubuntu 24.04 or newer, Debian 13 or newer | `sudo apt update && sudo apt install clang curl` |
   | Ubuntu 22.04 and Debian 12, whose `clang` is version 14 | `sudo apt update && sudo apt install clang-15 curl` |
   | Fedora, Red Hat Enterprise Linux 9 and its relatives, or newer | `sudo dnf install clang`; `curl` is there already |

   It asks for your password, which it does not show as you type, and then for a `Y`. The first half
   of the command, `apt update`, fetches the list of packages, which a new system does not have yet;
   `curl` is what step 3 downloads with. Then check the version, with `clang-15 --version` on
   Ubuntu 22.04 and Debian 12:

   ```sh
   clang --version
   ```

   The first line must name version 15 or higher. `baryon` finds `clang-15` and newer versioned
   names by itself.

3. Download the release and its checksum, and check the download:

   ```sh
   cd ~
   version=1.0.0
   name=baryon-$version-x86_64-unknown-linux-gnu
   curl -LO https://github.com/Baryon-Lang/Baryon/releases/download/v$version/$name.tar.gz
   curl -LO https://github.com/Baryon-Lang/Baryon/releases/download/v$version/$name.tar.gz.sha256
   sha256sum -c $name.tar.gz.sha256
   ```

   The last command prints `baryon-1.0.0-x86_64-unknown-linux-gnu.tar.gz: OK`. If it prints
   `FAILED`, the download is damaged: run the two `curl` lines again.

4. Unpack it and move it to `~/.local/baryon`:

   ```sh
   tar -xzf $name.tar.gz
   mkdir -p ~/.local
   mv $name ~/.local/baryon
   ```

5. Tell the shell where `baryon` is, now and in every new terminal. With `bash`, the default
   shell on most distributions:

   ```sh
   echo 'export PATH="$HOME/.local/baryon:$PATH"' >> ~/.bashrc
   source ~/.bashrc
   ```

   With `zsh`, write `~/.zshrc` in both lines instead.

6. Check the install:

   ```sh
   baryon --version
   ```

   It prints `baryon 1.0.0`. Go on to [Run a first program](#run-a-first-program).

## Build from source

Use this on a machine with no prebuilt download, or to get what the `main` branch holds today.

1. Install `clang` 15 or newer as in step 2 of [macOS](#macos) or [Linux](#linux), and `git`.

2. Install [rustup](https://rustup.rs) with the command on its home page. It installs the Rust
   version this repository pins the first time you build.

3. Get the source and build `baryon` and its runtime library. The first build takes a few
   minutes:

   ```sh
   cd ~
   git clone https://github.com/Baryon-Lang/Baryon.git
   cd Baryon
   cargo build --package driver --package runtime
   ```

4. Tell the shell where `baryon` is, now and in every new terminal. On Linux with `bash`, write
   `~/.bashrc` in both lines instead:

   ```sh
   echo 'export PATH="$HOME/Baryon/target/debug:$PATH"' >> ~/.zshrc
   source ~/.zshrc
   ```

5. Check the install:

   ```sh
   baryon --version
   ```

   It prints `baryon` and the version, such as `baryon 1.0.0`.

To update later, run `git pull` in `~/Baryon` and then the `cargo build` line again.

## Run a first program

`baryon --version` shows that the shell finds `baryon`. Building a program also needs `clang`
and the runtime library, so run one to check those too.

1. Make a folder for the program in your home folder:

   ```sh
   cd ~
   mkdir hello
   ```

2. Save the two lines below as `main.byn` in that folder. The second line starts with four spaces.
   If you have no code editor yet, type `nano hello/main.byn` in the terminal, copy the lines in,
   then press Ctrl+O and Enter to save and Ctrl+X to leave. In TextEdit on a Mac, choose
   **Format > Make Plain Text** first.

File `hello/main.byn`:

```python
def main():
    print("Hello, Baryon!")
```

3. Run it, by naming the program's folder:

```text
$ baryon run hello
Hello, Baryon!
```

The install works. From inside the folder, the same command is `baryon run .`, where `.` means
"the folder I am in".

The [beginner's guide](README.md#2-a-first-program) starts from this program, and
[Coding Baryon in VS Code](vscode.md) sets up an editor.

## Where everything is

| What | Where |
| --- | --- |
| The `baryon` program, from a download | `~/.local/baryon/baryon` |
| The `baryon` program, built from source | `~/Baryon/target/debug/baryon` |
| The runtime library every program is linked with | `libruntime.a`, in the same folder as `baryon` |
| The licenses | The same folder |

`baryon` looks for `libruntime.a` next to itself. Move or copy the whole folder, never `baryon`
alone.

An editor needs the full path of `baryon`, with no `~` in it. This prints it:

```sh
command -v baryon
```

On a Mac with a download it prints `/Users/<you>/.local/baryon/baryon`, where `<you>` is your
user name.

## Update or remove

To update a download, remove the old folder and repeat steps 3, 4 and 6 of your section with the
new version number. Step 5 does not need repeating.

```sh
rm -r ~/.local/baryon
```

To remove Baryon, run that command and delete the `export PATH=...baryon...` line from
`~/.zshrc` or `~/.bashrc`. Then delete the programs that `baryon run`
[keeps](../reference/commands.md#the-kept-program), up to 512 MB: `rm -rf ~/.cache/baryon` on Linux,
`rm -rf ~/Library/Caches/baryon` on macOS.

## Troubleshooting

| What you see | Why, and the fix |
| --- | --- |
| `command not found` after typing `baryon` | The shell does not know where `baryon` is. Do the "Tell the shell" step of your section again, then open a new terminal |
| `shasum` or `sha256sum` prints `FAILED`, or finds no checksum in the file | The download is damaged, or `version` is not a published release. Check the number against the [releases page](https://github.com/Baryon-Lang/Baryon/releases) and run step 3 again |
| ``version `GLIBC_2.34' not found (required by baryon)`` | This Linux is older than the download supports, as Debian 11, Ubuntu 20.04 and Red Hat Enterprise Linux 8 are. `ldd --version` prints its glibc version in the first line. Use a newer system, or [build from source](#build-from-source) |
| `cannot execute binary file: Exec format error` | The download is for another processor. `uname -m` prints yours: the Linux download needs `x86_64`. On `aarch64`, an ARM processor, [build from source](#build-from-source) |
| macOS says it cannot verify `baryon`, or that it is from an unidentified developer | The archive was downloaded with a browser, which marks it as quarantined. Clear the mark with `xattr -dr com.apple.quarantine ~/.local/baryon` |
| `` `clang` was not found; `baryon build` uses it to compile and link `` | `clang` is not installed. Do step 2 of your section |
| `` `clang` is version 14, and `baryon build` needs clang 15 or newer `` | The installed `clang` is too old. On Ubuntu 22.04 and Debian 12, run `sudo apt install clang-15`; on macOS, update the Command Line Tools in **System Settings > General > Software Update** |
| ``the runtime library `...libruntime.a` is missing`` | `baryon` was moved or copied away from `libruntime.a`. Put them in one folder again; from a download, repeat steps 3 and 4 |
| ``error: the package has no `main` function to run`` | The folder you named has no `main.byn` with a `main` function. Run `ls` to see which folder you are in, and name the folder that holds `main.byn` |
| ``baryon: hello holds `main.byn.txt` but no `main.byn` `` | The editor added an ending of its own. Rename the file with the command the message shows |
| ``error: this file is rich text``, or ``error: `“` is a typeset quote`` | The file was written in a word processor, or in TextEdit without **Format > Make Plain Text**. Type the program again in a code editor |
| ``baryon: main.byn is a file; name the folder that holds it instead: `.` `` | `baryon run` takes the program's folder, not a file. Write `baryon run .` inside the folder |
| ``clang could not compile the program, which is a bug in baryon``, and then `cannot open output file` | The second name after `baryon build` is a folder, or lies in a folder that does not exist. Name a file: `baryon build hello hello/program` |
| `baryon: hello: No such file or directory` | No folder of that name is inside the folder you are in. Run `ls` to see what is |
