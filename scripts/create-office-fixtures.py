"""Create known-content documents with the independent LibreOffice UNO writer."""
import os
import sys
import time
import uno
from com.sun.star.beans import PropertyValue


def prop(name, value):
    result = PropertyValue()
    result.Name = name
    result.Value = value
    return result


pipe, directory = sys.argv[1:]
local = uno.getComponentContext()
resolver = local.ServiceManager.createInstanceWithContext("com.sun.star.bridge.UnoUrlResolver", local)
context = None
for attempt in range(900):
    try:
        context = resolver.resolve("uno:pipe,name=" + pipe + ";urp;StarOffice.ComponentContext")
        break
    except Exception:
        time.sleep(0.1)
if context is None:
    raise RuntimeError("fixture office did not start")
desktop = context.ServiceManager.createInstanceWithContext("com.sun.star.frame.Desktop", context)


def save(document, extension, filter_name):
    path = os.path.join(directory, "sample." + extension)
    document.storeToURL(uno.systemPathToFileUrl(path), (prop("FilterName", filter_name), prop("Overwrite", True)))


try:
    document = desktop.loadComponentFromURL("private:factory/swriter", "_blank", 0, (prop("Hidden", True),))
    try:
        document.Text.String = "Привет MediaConvertor\nВторая строка 001"
        for extension, filter_name in (("doc", "MS Word 97"), ("docx", "Office Open XML Text"), ("odt", "writer8"), ("rtf", "Rich Text Format")):
            save(document, extension, filter_name)
    finally:
        document.close(True)
    document = desktop.loadComponentFromURL("private:factory/scalc", "_blank", 0, (prop("Hidden", True),))
    try:
        sheet = document.Sheets.getByIndex(0)
        for row, values in enumerate((("name", "value"), ("Привет", "001"))):
            for column, value in enumerate(values):
                sheet.getCellByPosition(column, row).String = value
        for extension, filter_name in (("xls", "MS Excel 97"), ("xlsx", "Calc MS Excel 2007 XML"), ("xlsm", "Calc MS Excel 2007 VBA XML"), ("ods", "calc8")):
            save(document, extension, filter_name)
    finally:
        document.close(True)
    document = desktop.loadComponentFromURL("private:factory/simpress", "_blank", 0, (prop("Hidden", True),))
    try:
        page = document.DrawPages.getByIndex(0)
        shape = document.createInstance("com.sun.star.drawing.TextShape")
        position = uno.createUnoStruct("com.sun.star.awt.Point")
        position.X = 1000
        position.Y = 1000
        size = uno.createUnoStruct("com.sun.star.awt.Size")
        size.Width = 20000
        size.Height = 5000
        shape.Position = position
        shape.Size = size
        page.add(shape)
        shape.String = "Привет MediaConvertor"
        for extension, filter_name in (("ppt", "MS PowerPoint 97"), ("pptx", "Impress MS PowerPoint 2007 XML"), ("odp", "impress8"), ("pps", "MS PowerPoint 97 AutoPlay"), ("ppsx", "Impress MS PowerPoint 2007 XML AutoPlay")):
            save(document, extension, filter_name)
    finally:
        document.close(True)
finally:
    desktop.terminate()
