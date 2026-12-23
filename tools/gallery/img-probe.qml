import Quickshell
import Quickshell.Io
import QtQuick
import Spectra.Mail.Html
import "shell/designs/minimal"

// The picture fixtures (content/pictures_tests.rs, GALLERY_PICTURES) in
// HtmlView at several pane widths: every picture is drawn in the shape of
// its bitmap (2%), is not wider than the pane, and is not 0 px. With
// GALLERY_OUT each case is saved as <name>-<width>.png.
// Prints "GALLERY OK img" or "GALLERY FAIL img: …".
ShellRoot {
    id: root

    property var fails: []
    property var cases: []
    property int step: 0

    function check(ok: bool, what: string): void {
        if (!ok)
            fails = fails.concat([what]);
    }

    function finish(): void {
        console.log(fails.length === 0 ? "GALLERY OK img (" + cases.length + " cases)" : "GALLERY FAIL img: " + fails.join(" | "));
        Qt.exit(fails.length === 0 ? 0 : 1);
    }

    function next(): void {
        if (step >= cases.length)
            return finish();
        const c = cases[step];
        view.width = c.w;
        view.textColor = c.ink;
        view.html = c.html;
        settle.restart();
    }

    function measure(): void {
        const c = cases[step];
        const r = view.report();
        const at = c.name + " at " + c.w + " px: ";
        check(r.pictures.length > 0, at + "no picture drawn");
        for (const p of r.pictures) {
            const have = p.w / p.h, want = p.naturalW / p.naturalH;
            check(p.h > 0 && p.w > 0, at + "empty picture");
            check(Math.abs(have / want - 1) <= 0.02, at + "drawn " + p.w + "x" + p.h + ", bitmap " + p.naturalW + "x" + p.naturalH);
            check(p.w * r.scale <= c.w + 1, at + "picture " + p.w + " px wide");
        }
        check(r.scale === 1 && r.contentWidth <= c.w, at + "laid out " + r.contentWidth + " px wide, scale " + r.scale);
        const dir = Quickshell.env("GALLERY_OUT") || "";
        if (dir === "") {
            step++;
            return next();
        }
        frame.height = Math.max(40, view.implicitHeight);
        frame.width = c.w;
        frame.grabToImage(res => {
            res.saveToFile(dir + "/img-" + c.name + "-" + c.w + ".png");
            root.step++;
            root.next();
        });
    }

    FileView {
        id: file
        path: Quickshell.env("GALLERY_PICTURES") || ""
        blockLoading: true
    }

    FloatingWindow {
        implicitWidth: 800
        implicitHeight: 600
        color: "#24273a"

        Rectangle {
            id: frame
            color: "#24273a"
            width: 800
            height: 600

            HtmlView {
                id: view
                fontFamily: Look.fontFamily
                baseFontSize: Look.type.body.size
            }
        }
    }

    Timer {
        id: settle
        interval: 150
        onTriggered: root.measure()
    }

    Timer {
        interval: 200
        running: true
        onTriggered: {
            const all = JSON.parse(file.text() || "{}");
            const list = [];
            for (const k of Object.keys(all))
                for (const w of [760, 420, 320])
                    list.push({
                        name: k,
                        w: w,
                        html: all[k].html,
                        ink: all[k].ink
                    });
            root.cases = list;
            root.check(list.length >= 30, "only " + list.length + " cases");
            root.next();
        }
    }
}
