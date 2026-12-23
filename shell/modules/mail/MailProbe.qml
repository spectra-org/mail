pragma Singleton

import Quickshell
import QtQuick

// tools/budget-probe: when each step to the first rows happened, and
// what a `j` step built (StepProbe); times and counts, nothing of a mail.
// Off unless SPECTRA_MAIL_PROBE=1.
Singleton {
    id: root

    readonly property bool on: Quickshell.env("SPECTRA_MAIL_PROBE") === "1"
    // The first list came (its steps are printed once).
    property bool listed: false

    signal counted(string what)

    function count(what: string): void {
        if (on)
            counted(what);
    }

    function at(stage: string): void {
        if (on)
            console.log("MAIL PROBE at " + stage + " " + Date.now());
    }
}
