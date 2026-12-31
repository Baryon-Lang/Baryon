"""Writes the files with text layers of `crates/driver/tests/build/gimp_texts.rs`: has GIMP 3.2 save
`texts-newer.xcf` and GIMP 2.8 `texts-older.xcf`. Run it as root, after `../gimp/prepare_gimp.sh`:

    python3 record_texts.py /opt/gimp /opt/gimp28

With a folder that holds the file that `texts.byn` wrote, it has GIMP open that, say what each text
is, and write it anew, which must leave it in its place:

    python3 record_texts.py /opt/gimp folder
"""

import os
import shutil
import subprocess
import sys

import record

SCRIPT = "exec(open('/work/texts/inside_gimp_texts.py').read())"


def older_gimp(root):
    """Runs `inside_gimp_2_8_texts.scm`, and gives the file it saves."""
    work = os.path.join(root, "work", "texts")
    os.makedirs(work, exist_ok=True)
    shutil.copy(os.path.join(record.HERE, "inside_gimp_2_8_texts.scm"), work)
    environment = {"HOME": "/root", "LANG": "C.UTF-8", "PATH": "/usr/bin:/usr/sbin:/bin"}
    command = ["chroot", root, "/usr/bin/gimp-console-2.8", "-i"]
    command += ["-b", '(load "/work/texts/inside_gimp_2_8_texts.scm")']
    subprocess.run(command, env=environment, check=True, timeout=300)
    return f"{work}/older.xcf"


def main():
    """Records GIMP's files, or checks ours."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work", "texts")
    os.makedirs(work, exist_ok=True)
    shutil.copy(os.path.join(record.HERE, "inside_gimp_texts.py"), work)
    ours = f"{sys.argv[2]}/written-texts.xcf"
    if os.path.exists(ours):
        shutil.copy(ours, f"{work}/written.xcf")
        record.run(root, f"ACTION='change'; {SCRIPT}")
        return
    record.run(root, f"ACTION='save'; {SCRIPT}")
    older = older_gimp(os.path.join(sys.argv[2], "root"))
    for name, path in [("newer", f"{work}/newer.xcf"), ("older", older)]:
        with open(path, "rb") as file:
            data = file.read()
        with open(f"{record.HERE}/texts-{name}.xcf", "wb") as file:
            file.write(record.repacked(data, 2) if name == "newer" else data)


if __name__ == "__main__":
    main()
