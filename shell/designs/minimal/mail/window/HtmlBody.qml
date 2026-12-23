import QtQuick
import Spectra.Mail.Html
import "../../../../core"
import "../../../../modules/mail"
import "../.."

// A mail's HTML (M15): the service's sanitised, painted HTML laid out by
// litehtml (the Spectra.Mail.Html plugin) in the window's font. Links
// open only on a click; text selects with the mouse, Ctrl+A and Ctrl+C.
// Loaded by MessageBody, which falls back to the plain text without the
// plugin.
//   body (a message's body: html, ink)
HtmlView {
    property var body: null
    Component.onCompleted: Mail.probeCount("html")

    height: contentHeight
    html: body?.html ?? ""
    fontFamily: Look.fontFamily
    baseFontSize: Look.type.body.size
    textColor: body?.ink || Theme.onSurface
    selectionColor: Theme.primaryContainer
    selectedTextColor: Theme.onPrimaryContainer
    onLinkActivated: link => AppScope.openUrl(link)
}
