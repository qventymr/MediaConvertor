"""Trusted UNO bridge shipped inside the Rust executable; never execute input macros."""
import sys
import time
import uno
import unohelper
from com.sun.star.beans import PropertyValue
from com.sun.star.task import XInteractionAbort, XInteractionHandler


class AbortInteraction(unohelper.Base, XInteractionHandler):
    def handle(self, request):
        for continuation in request.getContinuations():
            if isinstance(continuation, XInteractionAbort):
                continuation.select()
                return
        raise RuntimeError("interactive document requests are not allowed")


def prop(name, value):
    result = PropertyValue()
    result.Name = name
    result.Value = value
    return result


def main():
    pipe_name, source, destination, filter_name = sys.argv[1:]
    local = uno.getComponentContext()
    resolver = local.ServiceManager.createInstanceWithContext(
        "com.sun.star.bridge.UnoUrlResolver", local
    )
    context = None
    deadline = time.monotonic() + 90
    while time.monotonic() < deadline:
        try:
            context = resolver.resolve(
                "uno:pipe,name=" + pipe_name + ";urp;StarOffice.ComponentContext"
            )
            break
        except Exception:
            time.sleep(0.1)
    if context is None:
        raise RuntimeError("LibreOffice did not start")
    desktop = context.ServiceManager.createInstanceWithContext(
        "com.sun.star.frame.Desktop", context
    )
    print("UNO connected", file=sys.stderr, flush=True)
    document = desktop.loadComponentFromURL(
        uno.systemPathToFileUrl(source), "_blank", 0,
        (prop("Hidden", True), prop("ReadOnly", True),
         prop("MacroExecutionMode", 0),  # MacroExecMode.NEVER_EXECUTE
         prop("UpdateDocMode", 0),       # UpdateDocMode.NO_UPDATE
         prop("InteractionHandler", AbortInteraction())),
    )
    if document is None:
        raise RuntimeError("LibreOffice cannot open this document")
    print("Document loaded with macros and updates disabled", file=sys.stderr, flush=True)
    properties = [prop("FilterName", filter_name), prop("Overwrite", False)]
    if filter_name == "Text (encoded)":
        properties.append(prop("FilterOptions", "UTF8,LF"))
    document.storeToURL(
        uno.systemPathToFileUrl(destination),
        tuple(properties),
    )
    print("Document exported", file=sys.stderr, flush=True)
    # storeToURL completes and closes the export before returning. This is a
    # disposable office instance: the Rust process guard / Job Object terminates
    # it after export. Avoid UNO close/terminate, which can crash during teardown
    # of read-only Writer documents after a successful conversion.


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        print("LibreOffice: " + str(error), file=sys.stderr)
        sys.exit(1)
