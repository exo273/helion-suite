"""Headless editing smoke test for trusted local ODF audit fixtures.

Run with the UNO-enabled interpreter from LibreOffice. No application dependency.
"""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import uuid


FIXTURES = ("charborder.odt", "math.odp", "fdo77027.odp", "conditional.ods")


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def exercise(pipe, source, output):
    import uno
    from com.sun.star.beans import PropertyValue
    from com.sun.star.connection import NoConnectException

    def prop(name, value):
        p = PropertyValue()
        p.Name, p.Value = name, value
        return p

    context = uno.getComponentContext()
    resolver = context.ServiceManager.createInstanceWithContext(
        "com.sun.star.bridge.UnoUrlResolver", context
    )
    url = f"uno:pipe,name={pipe};urp;StarOffice.ComponentContext"
    for _ in range(100):
        try:
            remote = resolver.resolve(url)
            break
        except NoConnectException:
            time.sleep(0.1)
    else:
        raise RuntimeError("LibreOffice did not accept the local connection")

    desktop = remote.ServiceManager.createInstanceWithContext(
        "com.sun.star.frame.Desktop", remote
    )

    def load(path):
        options = (prop("Hidden", True), prop("MacroExecutionMode", 0),
                   prop("UpdateDocMode", 0))
        doc = desktop.loadComponentFromURL(path.as_uri(), "_blank", 0, options)
        require(doc is not None, f"Cannot open {path}")
        return doc

    def find_frame(doc, text):
        frames = doc.TextFrames
        for key in frames.ElementNames:
            frame = frames.getByName(key)
            if frame.String == text:
                return frame
        raise RuntimeError(f"Missing editable text frame containing {text!r}")

    for name in FIXTURES:
        out = output / name
        doc = load(source / name)
        try:
            if name.endswith(".odp"):
                formula = doc.DrawPages[0][0].Model
                require(formula.Formula.strip(), f"Empty formula in {name}")
                formula.Formula = "b = 27"
            elif name.endswith(".odt"):
                frame = find_frame(doc, "Character prop")
                cursor = frame.createTextCursor()
                cursor.gotoEnd(False)
                require(cursor.goLeft(1, True), "Missing final character")
                cursor.String = "ps"
            else:
                sheet = doc.Sheets.getByName("Orders")
                require(sheet.getCellRangeByName("F2").Value == 96, "Expected F2 = 96")
                sheet.getCellRangeByName("D2").Value = 15
                doc.calculateAll()
                require(sheet.getCellRangeByName("F2").Value == 480, "Expected F2 = 480")
            doc.setModified(True)
            doc.storeAsURL(out.as_uri(), (prop("Overwrite", False),))
        finally:
            doc.close(True)

        saved = load(out)
        try:
            if name.endswith(".odp"):
                expression = saved.DrawPages[0][0].Model.Formula
                require("".join(expression.split()) == "b=27", expression)
            elif name.endswith(".odt"):
                find_frame(saved, "Character props")
            else:
                cell = saved.Sheets.getByName("Orders").getCellRangeByName("F2")
                require(cell.Formula.startswith("=") and cell.Value == 480, cell.Formula)
            print(f"PASS {name}", flush=True)
        finally:
            saved.close(True)
    desktop.terminate()


def run(office, source, output):
    program = office.parent
    # Match the server's interfaces even when using a separate PyUNO installation.
    registry = [program / "types" / name for name in ("offapi.rdb", "oovbaapi.rdb")]
    require(all(p.is_file() for p in registry), f"Missing UNO types in {program}")
    os.environ["URE_MORE_TYPES"] = " ".join(p.as_uri() for p in registry)
    server = os.environ.copy()
    for key in ("URE_BOOTSTRAP", "URE_MORE_TYPES", "UNO_PATH", "PYTHONHOME", "PYTHONPATH"):
        server.pop(key, None)
    output.mkdir()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for name in FIXTURES:
            shutil.copyfile(source / name, root / name)
        pipe = "helion" + uuid.uuid4().hex
        process = subprocess.Popen([
            str(office), "-env:UserInstallation=" + (root / "profile").as_uri(),
            "--headless", "--norestore", "--accept=pipe,name=" + pipe + ";urp;",
        ], env=server)
        try:
            exercise(pipe, root, output)
        finally:
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.terminate()
                process.wait(timeout=5)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit("Usage: check_uno.py /path/to/program/soffice STRICT_DIR NEW_OUTPUT_DIR")
    run(*(Path(p).resolve() for p in sys.argv[1:]))
