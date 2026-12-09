"""Translate the tests of ERFA's `t_erfa_c.c` into a Baryon fixture program for `erfa`.

Usage, with pyerfa installed (its docstrings give each routine's inputs and outputs):

    python3 translate.py <t_erfa_c.c> <out.byn> "<docstring line>" <routine> [<routine> ...]

Each `t_<routine>` function of `t_erfa_c.c` becomes a Baryon function of the same name. Inputs
and checks are copied; each `eraX(...)` call becomes `x(...)` with `pyerfa`'s argument order,
its outputs assigned in `pyerfa`'s result order (an output named as an input is the input
updated in place; the rest follow the inputs in C order). A `viv(j, 0)` status check is
dropped, since `erfa` raises `ErfaError` instead; a call whose check expects a negative status
becomes a `try` that reports a failure if nothing is raised. `eraApio13`, which tranche 1 does
not port, becomes the steps of its body. The program `main` runs every function, then prints
`done`.
"""

import re
import sys

import erfa


SRC = ""  # the text of t_erfa_c.c, which `main` reads

def sig(n):
    d = getattr(erfa, n).__doc__
    m = re.search(r"Parameters\n\s*-+\n(.*?)\n\s*Returns\n\s*-+\n(.*?)(\n\s*\n|Notes)", d, re.S)
    if not m:
        return [], []
    ps = re.findall(r"^\s*(\w+) : ", m.group(1), re.M)
    rs = re.findall(r"^\s*(\w+) : ", m.group(2), re.M)
    return ps, rs

def split_args(s):
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch == "," and depth == 0:
            out.append(cur.strip()); cur = ""; continue
        depth += ch in "([{" ; depth -= ch in ")]}"
        cur += ch
    if cur.strip(): out.append(cur.strip())
    return out

def expr(e):
    e = re.sub(r"\[(\w+)\]\[(\w+)\]", r"[\1, \2]", e)
    e = re.sub(r"\(int\)\s*", "", e)
    e = e.replace("'-'", '"-"').replace("'+'", '"+"')
    e = re.sub(r"\bERFA_(\w+)", r"\1", e)
    e = re.sub(r"\bera([A-Z]\w*)\(", lambda m: m.group(1).lower() + "(", e)
    return e

def translate(name):
    m = re.search(r"static void t_%s\(int \*status\s*\)\n.*?\n\{(.*?)\n\}" % name, SRC, re.S)
    if not m:
        return f"# no test for {name}\n"
    body = re.sub(r"/\*.*?\*/", "", m.group(1), flags=re.S)
    arrays = {}
    for d in re.findall(r"double\s+([^;]*);", body):
        for v in split_args(d):
            mm = re.match(r"(\w+)((?:\[\d+\])+)", v)
            if mm:
                arrays[mm.group(1)] = mm.group(2)
    out = [f"def t_{name}() -> Raises[None, ErfaError]:"]
    declared = set()
    renamed = {}
    stmts = [s.strip() for s in body.split(";")]
    for index, s in enumerate(stmts):
        s = " ".join(s.split())
        decl = re.match(r"^double\s+(.*)$", s)
        if decl and "=" in decl.group(1):
            for item in split_args(decl.group(1)):
                if "=" not in item:
                    continue
                name, value = [x.strip() for x in item.split("=", 1)]
                if name.endswith("[]"):
                    items = [v.strip() for v in value.strip("{} ").split(",")]
                    out.append(f"    {name[:-2]} = Vec3({', '.join(items)})")
                else:
                    out.append(f"    {name} = {value}")
            continue
        if not s or re.match(r"^(double|int|char|eraASTROM|eraLDBODY)\b", s):
            continue
        expected_status = None
        for later in stmts[index + 1:]:
            later = " ".join(later.split())
            if re.match(r"^(?:\w+\s*=\s*)?era\w+\s*\(", later):
                break
            mm = re.match(
                r"^viv\s*\(\s*j\s*,\s*(-?\d+)\s*,\s*(\"[^\"]*\")\s*,\s*(\"[^\"]*\")", later
            )
            if mm:
                expected_status = (int(mm.group(1)), mm.group(2), mm.group(3))
                break
        s = re.sub(r"^\(void\)\s*", "", s)
        if s.startswith("eraApio13("):
            a = [x.lstrip("&") for x in split_args(s[len("eraApio13("):-1])]
            out.append(f"    tai1, tai2 = utctai({a[0]}, {a[1]})")
            out.append("    tt1, tt2 = taitt(tai1, tai2)")
            out.append(f"    ut11, ut12 = utcut1({a[0]}, {a[1]}, {a[2]})")
            out.append("    sp = sp00(tt1, tt2)")
            out.append("    theta = era00(ut11, ut12)")
            out.append(f"    refa, refb = refco({a[8]}, {a[9]}, {a[10]}, {a[11]})")
            arguments = ", ".join(a[3:8])
            out.append(f"    {a[12]} = apio(sp, theta, {arguments}, refa, refb)")
            continue
        call = re.match(r"^(?:(\w+)\s*=\s*)?era(\w+)\s*\((.*)\)$", s)
        if call:
            target, fn, args = call.group(1), call.group(2).lower(), split_args(call.group(3))
            ps, rs = sig(fn)
            ins = args[: len(ps)]
            outs = []
            k = len(ps)
            for r in rs:
                if r == "c_retval":
                    continue
                if r in ps:
                    outs.append(args[ps.index(r)])
                else:
                    outs.append(args[k]); k += 1
            outs = [o.lstrip("&") for o in outs]
            if "c_retval" in rs and target:
                if target == fn:
                    renamed[target] = "value"
                    target = "value"
                outs = [target] + outs
            ins = [expr(a.lstrip("&")) for a in ins]
            ins = [re.sub(r"^0+(\d)", r"\1", x) for x in ins]
            for o in outs:
                if o in arrays: declared.add(o)
            lhs = ", ".join(outs)
            line = f"{fn}({', '.join(ins)})"
            line = f"{lhs} = {line}" if lhs else line
            if expected_status is not None and expected_status[0] < 0:
                status, routine, test = expected_status
                out.append("    try:")
                out.append(f"        {line}")
                out.append(f'        print("{routine[1:-1]} failed: {test[1:-1]} raised nothing")')
                out.append("    except ErfaError:")
                out.append("        pass")
            else:
                out.append(f"    {line}")
            continue
        chk = re.match(r"^(vvd|viv)\s*\((.*)\)$", s)
        if chk:
            a = split_args(chk.group(2))
            if chk.group(1) == "viv" and a[0].strip() == "j":
                continue
            a = [renamed.get(x, x) for x in a[:-1]]
            a = [expr(x) for x in a]
            a = [re.sub(r"\b0+(\d)", r"\1", x) if not re.search(r"[.eE\"]", x) else x for x in a]
            kind = "vvs" if '"' in a[1] and chk.group(1) == "viv" else chk.group(1)
            out.append(f"    {kind}({', '.join(a)})")
            continue
            out.append(f"    {chk.group(1)}({', '.join(a)})")
            continue
        asg = re.match(r"^(\w+)((?:\[\d+\])*)\s*=\s*(.*)$", s)
        if asg:
            v, idx, val = asg.groups()
            if idx and v not in declared:
                shape = arrays[v]
                kinds = {"[3]": "Vec3", "[3][3]": "Mat3", "[2][3]": "PV"}
                kind = kinds.get(shape, "UNKNOWN" + shape)
                out.append(f"    {v} = {kind}.zeros()")
                declared.add(v)
            out.append(f"    {v}{expr(idx) if idx else ''} = {expr(val)}")
            continue
        out.append(f"    # UNTRANSLATED: {s}")
    return "\n".join(out) + "\n"



def wrap(line):
    """Splits a call line past 100 columns after its opening bracket, as `cargo fmt` would."""
    if len(line) <= 100 or not line.endswith(")") or "(" not in line:
        return line
    head, arguments = line[:-1].split("(", 1)
    return f"{head}(\n        {arguments}\n    )"


def main():
    """Reads `t_erfa_c.c` and writes the fixture program, as the module docstring says."""
    global SRC
    SRC = open(sys.argv[1]).read()
    out, title, names = sys.argv[2], sys.argv[3], sys.argv[4:]
    body = "\n\n".join(translate(n) for n in names) + "\n"
    body = body.replace("    ir()\n", "    r = ir()\n").replace("    zp()\n", "    p = zp()\n")
    body = re.sub(r"(\w)\+(\w)", r"\1 + \2", body)
    SIZES = {"Vec3": (3,), "Mat3": (3, 3), "PV": (2, 3)}
    def collapse(m):
        var, kind, rest = m.group(1), m.group(2), m.group(3)
        values = {}
        for line in rest.splitlines():
            mm = re.match(r"    %s\[([\d, ]+)\] = (.*)$" % var, line)
            values[tuple(int(x) for x in mm.group(1).split(","))] = mm.group(2)
        shape = SIZES[kind]
        if len(shape) == 1:
            if len(values) != 3: return m.group(0)
            return f"    {var} = {kind}({', '.join(values[(i,)] for i in range(3))})\n"
        if len(values) != shape[0] * shape[1]: return m.group(0)
        rows = [
            "(" + ", ".join(values[(i, j)] for j in range(shape[1])) + ")" for i in range(shape[0])
        ]
        one = f"    {var} = {kind}({', '.join(rows)})"
        if len(one) <= 100: return one + "\n"
        return f"    {var} = {kind}(\n" + "".join(f"        {r},\n" for r in rows) + "    )\n"
    filled = r"    (\w+) = (Vec3|Mat3|PV)\.zeros\(\)\n((?:    \1\[[\d, ]+\] = .*\n)+)"
    body = re.sub(filled, collapse, body)
    body = re.sub(r"\n{3,}", "\n\n\n", body).strip() + "\n"
    body = "".join(wrap(line) + "\n" for line in body.splitlines())
    used = set(names)
    if "= apio(sp, theta" in body:
        used |= {"utctai", "taitt", "utcut1", "sp00", "era00", "refco", "apio"}
    used |= {c for c in ("WGS84", "GRS80", "WGS72") if re.search(r"\b%s\b" % c, body)}
    used = sorted(used)
    imports = []
    line = "from erfa import ErfaError, Mat3, PV, Vec3"
    for n in used:
        if len(line) + len(n) + 2 > 100:
            imports.append(line); line = "from erfa import " + n
        else:
            line += ", " + n
    imports.append(line)
    calls = "\n".join(f"    t_{n}()" for n in names)
    text = (
        f'"""{title}\n\n'
        "Each `t_` function is the test of the same name in ERFA 2.0.1's `t_erfa_c.c`, with its"
        " inputs,\nexpected values and tolerances, translated by `README.md`'s script. A check"
        " that fails prints a\nline, as `t_erfa_c.c` does; `main` prints `done` at the end.\n"
        '"""\n\n'
        + "\n".join(imports)
        + "\n\nfrom check import viv, vvd, vvs\n\n\n"
        + body
        + "\n\ndef main() -> Raises[None, ErfaError]:\n"
        + calls
        + '\n    print("done")\n'
    )
    open(out, "w").write(text)
    print(out, text.count("\n"))


if __name__ == "__main__":
    main()
