import Quickshell
import Quickshell.Io
import QtQuick
import Spectra.Mail.Html
import "shell/designs/minimal"

// Every demo HTML mail in HtmlView off-screen (render.sh with
// GALLERY_ENTRY=html-probe.qml; M15): at a wide pane (760 px) no block
// holding a sentence is narrower than 200 px (Qt's rich text drew a
// notification's text in a column a few pixels wide); at a wide and a
// narrow pane (420 px), and at the owner's pane widths (790, 1100 px) the
// layout fits without scaling, nothing reaches
// past the right edge, the height is not 0 and ends near the text (no
// empty stretch below it), and Ctrl+A selects the text.
// Prints "GALLERY OK html" or "GALLERY FAIL html: …".
ShellRoot {
    id: root

    property var fails: []

    function check(ok: bool, what: string): void {
        if (!ok)
            fails = fails.concat([what]);
    }

    function run(): void {
        const bodies = JSON.parse(htmlFile.text() || "{}");
        const keys = Object.keys(bodies).filter(k => (bodies[k].html ?? "") !== "");
        check(keys.length >= 8, "only " + keys.length + " HTML mails in GALLERY_HTML");
        for (const k of keys) {
            for (const w of [760, 420, 790, 1100]) {
                view.width = w;
                view.textColor = bodies[k].ink || "#cad3f5";
                view.html = bodies[k].html;
                const r = view.report();
                const at = k + " at " + w + " px: ";
                check(r.contentHeight > 0, at + "no height");
                check(r.contentHeight - r.textBottom <= 160, at + r.contentHeight + " px tall, its text ends at " + r.textBottom);
                check(view.implicitHeight === r.contentHeight, at + "implicitHeight " + view.implicitHeight + ", content " + r.contentHeight);
                check(r.scale === 1 && r.contentWidth <= w, at + "laid out " + r.contentWidth + " px wide");
                check(r.textRight <= w + 1, at + "text reaches " + r.textRight + " px");
                if (w === 760)
                    check(r.narrowestTextBlock < 0 || r.narrowestTextBlock >= 200, at + "text in a column " + r.narrowestTextBlock + " px wide: " + r.narrow.join("; "));
                view.selectAll();
                check(view.selectedText.length > 40, at + "Ctrl+A selects " + view.selectedText.length + " characters");
                view.html = "";
            }
        }
        // The measure itself: a sentence squeezed into a 30 px cell is caught.
        view.width = 760;
        view.html = "<table width=\"100%\"><tr><td width=\"30\">A sentence squeezed into a narrow column of a table, word by word.</td><td>x</td></tr></table>";
        check(view.report().narrowestTextBlock < 200, "the probe misses a squeezed column");
        view.html = "";
        console.log(fails.length === 0 ? "GALLERY OK html (" + keys.length + " mails)" : "GALLERY FAIL html: " + fails.join(" | "));
        Qt.exit(fails.length === 0 ? 0 : 1);
    }

    FileView {
        id: htmlFile
        path: Quickshell.env("GALLERY_HTML") || ""
        blockLoading: true
    }

    FloatingWindow {
        implicitWidth: 800
        implicitHeight: 600
        color: "#24273a"

        HtmlView {
            id: view
            fontFamily: Look.fontFamily
            baseFontSize: Look.type.body.size
        }
    }

    Timer {
        interval: 200
        running: true
        onTriggered: root.run()
    }
}
