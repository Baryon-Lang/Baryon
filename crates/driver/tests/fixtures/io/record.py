"""Writes `bytes_io.txt`: what `bytes_io.byn` prints, made by Python 3.13 with the same calls.

Run it from this directory.
"""

import contextlib
import io
from io import BytesIO


def shown(data):
    """The bytes as numbers."""
    return " ".join(str(byte) for byte in data)


def main():
    """Fixed calls, then random ones."""
    memory = BytesIO(b"Tycho Brahe")
    print(memory.tell())
    print(memory.read(5).decode())
    print(memory.tell())
    print(memory.read().decode())
    print(memory.tell())
    print(len(memory.read()))
    print(len(memory.read(3)))
    print(memory.write(b"!"))
    print(memory.getvalue().decode())
    print(memory.seek(6))
    print(memory.write(b"KEP"))
    print(memory.getvalue().decode())
    print(memory.seek(-2, 2))
    print(memory.read().decode())
    print(memory.seek(-3, 1))
    print(memory.seek(-99, 1))
    print(memory.seek(15))
    print(len(memory.read()))
    print(memory.tell())
    print(memory.write(b"x"))
    print(shown(memory.getvalue()))
    for call in [
        lambda: memory.seek(-1),
        lambda: memory.seek(0, 3),
        lambda: memory.truncate(-2),
    ]:
        try:
            call()
        except ValueError as error:
            print(error, memory.tell())
    print(memory.truncate(4))
    print(memory.tell())
    print(memory.getvalue().decode())
    print(memory.truncate(9))
    print(memory.getvalue().decode())
    print(memory.seek(2))
    print(memory.truncate())
    with io.BytesIO() as empty:
        print(empty.tell())
        print(len(empty.getvalue()))
        print(len(empty.read()))
        print(empty.write(b""))

    state = 7
    memory = BytesIO()
    for _ in range(3000):
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        call, size = (state >> 16) % 5, (state >> 8) % 40
        if call == 0:
            print("read", shown(memory.read(size - 1)))
        elif call in (1, 2):
            print("write", memory.write(bytes([size]) * size))
        elif call == 3:
            print("seek", memory.seek(size * 7))
        else:
            print("truncate", memory.truncate(size * 9))
            print(memory.tell())
    print(shown(memory.getvalue()))


with open("bytes_io.txt", "w", encoding="utf-8") as file, contextlib.redirect_stdout(file):
    main()
