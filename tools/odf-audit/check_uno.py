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
from xml.etree import ElementTree
from zipfile import ZipFile


FIXTURES = ("charborder.odt", "math.odp", "fdo77027.odp", "conditional.ods")


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def source_geometry(path):
    """Read the first formula frame in the two strict Helion fixtures."""
    draw = "{urn:oasis:names:tc:opendocument:xmlns:drawing:1.0}"
    svg = "{urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0}"
    with ZipFile(path) as package:
        root = ElementTree.fromstring(package.read("content.xml"))
    frame = root.find(f".//{draw}frame[{draw}object]")
    require(frame is not None, f"Missing object frame in {path.name}")
    values = [frame.get(svg + key, "") for key in ("x", "y", "width", "height")]
    require(all(v.endswith("pt") for v in values), "Expected Helion frame in points")
    return tuple(round(float(v[:-2]) * 2540 / 72) for v in values)


def bar_part(package, path):
    parts = [name for name in package.namelist()
             if name.startswith("HelionBars") and name.endswith("/content.xml")]
    require(len(parts) == 1, f"Expected a single linked bar chart in {path.name}")
    return parts[0]


def gradient_colors(path):
    """Return the source ink and rendered stops of the linked bar series."""
    ns = {key: f"urn:oasis:names:tc:opendocument:xmlns:{key}:1.0"
          for key in ("style", "chart")}
    ns["draw"] = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
    draw = "{" + ns["draw"] + "}"
    with ZipFile(path) as package:
        part = bar_part(package, path)
        chart = ElementTree.fromstring(package.read(part))
        styles = ElementTree.fromstring(package.read(part.rsplit("/", 1)[0] + "/styles.xml"))
    series = chart.find(".//chart:series", ns)
    require(series is not None, "Missing linked bar series")
    key = series.get("{" + ns["chart"] + "}style-name")
    props = next((node.find("style:graphic-properties", ns)
                  for node in chart.findall(".//style:style", ns)
                  if node.get("{" + ns["style"] + "}name") == key), None)
    require(props is not None and props.get(draw + "fill") == "gradient",
            "Missing gradient on linked bar series")
    name = props.get(draw + "fill-gradient-name")
    gradient = next((g for g in styles.findall(".//draw:gradient", ns)
                     if g.get(draw + "name") == name), None)
    require(gradient is not None, f"Missing gradient definition {name}")
    return tuple(node.attrib[draw + key].lower() for node, key in (
        (props, "fill-color"), (gradient, "start-color"), (gradient, "end-color")))


def check_bar_series(path):
    # Recalculating the cell alone does not prove its linked chart refreshed.
    ns = {key: f"urn:oasis:names:tc:opendocument:xmlns:{key}:1.0"
          for key in ("chart", "office", "table")}
    with ZipFile(path) as package:
        chart = ElementTree.fromstring(package.read(bar_part(package, path)))
    series = chart.findall(".//chart:series", ns)
    require(len(series) == 1, "Expected a single data series")
    address = series[0].get("{" + ns["chart"] + "}values-cell-range-address", "")
    require(address.replace("'", "").replace("$", "") == "Orders.F2:Orders.F9", address)
    value = "{" + ns["office"] + "}value"
    numbers = [float(cell.get(value)) for cell in chart.iterfind(".//table:table-cell", ns)
               if value in cell.attrib]
    require(numbers == [480, 450, 360, 256, 188, 900, 470, 540],
            f"Unexpected data bar values after Calc save: {numbers}")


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

    def frame_geometry(doc):
        shape = doc.DrawPages[0][0]
        pos, size = shape.Position, shape.Size
        require(size.Width > 0 and size.Height > 0, "Empty formula frame")
        return pos.X, pos.Y, size.Width, size.Height

    def expression(doc):
        model = doc.DrawPages[0][0].Model
        require(model is not None, "Missing editable Impress object")
        return "".join(model.Formula.split())

    for name in FIXTURES:
        out = output / name
        path = source / name
        if name.endswith(".odp"):
            # First save without editing. Replacing an expression immediately
            # can hide a broken import or the loss of the model during save.
            original = load(path)
            try:
                before = expression(original)
                initial = frame_geometry(original)
                source_box = source_geometry(path)
                if initial != source_box:
                    print(f"WARN {name} import (1/100 mm) {source_box} -> {initial}", flush=True)
                expected = "a=a" if name == "math.odp" else "test"
                require(expected in before, f"Unexpected expression in {name}: {before}")
                path = source / ("unchanged-" + name)
                original.storeAsURL(path.as_uri(), (prop("Overwrite", False),))
            finally:
                original.close(True)

        doc = load(path)
        try:
            if name.endswith(".odp"):
                require(expression(doc) == before, f"Formula changed on save in {name}")
                reopened = frame_geometry(doc)
                # Report layout drift separately from formula editability.
                if initial != reopened:
                    print(f"WARN {name} frame (1/100 mm) {initial} -> {reopened}", flush=True)
                doc.DrawPages[0][0].Model.Formula = "b = 27"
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

        if name.endswith(".ods"):
            check_bar_series(out)
            require(gradient_colors(path) == gradient_colors(out),
                    "Calc changed the rule color or the rendered gradient")
        saved = load(out)
        try:
            if name.endswith(".odp"):
                edited = expression(saved)
                require(edited == "b=27", edited)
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
