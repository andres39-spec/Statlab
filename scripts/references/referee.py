"""
The Python side of `cargo xtask referee` (xtask/src/referee/): it runs StatLab's Show-code Python,
the scripts the builders in crates/statlab-report write, so the Rust can hold the engine's numbers
to them. It does nothing on its own.

It first writes one line, the versions of Python, NumPy and SciPy, then reads one JSON request a
line, {"code": "..."}, runs the code in a namespace of its own and answers on one line with
{"value": result} or {"error": "ValueError: ..."}. As v1's worker did, NumPy arrays and numbers in
the script's `result` become lists and plain numbers, and nan or infinite values become null. What
the script prints is kept out of the answers.
"""
import contextlib
import io
import json
import math
import sys
import traceback


def plain(value):
    if hasattr(value, "tolist"):
        value = value.tolist()
    if isinstance(value, float):
        return value if math.isfinite(value) else None
    if isinstance(value, dict):
        return {str(key): plain(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [plain(item) for item in value]
    return value


def answer(code):
    namespace = {}
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            exec(code, namespace)
        return json.dumps({"value": plain(namespace["result"])}, allow_nan=False)
    except BaseException as error:  # the script's error is the answer, as the app showed it
        return json.dumps({"error": traceback.format_exception_only(error)[-1].strip()})


def main():
    import numpy
    import scipy

    out = sys.stdout
    out.write(json.dumps({"python": sys.version.split()[0], "numpy": numpy.__version__, "scipy": scipy.__version__}) + "\n")
    out.flush()
    for line in sys.stdin:
        out.write(answer(json.loads(line)["code"]) + "\n")
        out.flush()


main()
