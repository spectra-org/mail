import QtQuick
import "../../../../../modules/mail"
import "../.."
import "tree.js" as Tree

// One account's mailboxes in Proton's order (SB1a), then its folders
// (folder glyphs in their colour) and labels (colour dots), each with its
// count; drop targets for dragged mail (DD2).
//   account, one (the only account: the unified views are its boxes),
//   parts ("system", "folders", "labels"), captions (a title per group),
//   indent, width
Column {
    id: root

    property string account: ""
    property bool one: false
    property var parts: ["system", "folders", "labels"]
    property bool captions: false
    property int indent: 0

    readonly property var system: parts.indexOf("system") >= 0 ? Tree.system(Mail.mailboxes, Mail.views, account, one) : []
    readonly property var folders: parts.indexOf("folders") >= 0 ? Tree.folders(Mail.mailboxes, account) : []
    readonly property var labels: parts.indexOf("labels") >= 0 ? Tree.labels(Mail.mailboxes, account) : []

    spacing: 2

    component Box: SideItem {
        required property var modelData
        readonly property bool tag: modelData.kind === "tag"
        width: root.width
        indent: root.indent
        icon: tag ? "" : MailLook.roleIcon(modelData.role, modelData.kind)
        dot: tag ? MailLook.folderColor(modelData.name) : "transparent"
        tint: !tag && Tree.own(modelData) ? MailLook.folderColor(modelData.name) : "transparent"
        text: modelData.name
        count: Tree.count(modelData)
        accent: modelData.role === "inbox"
        selected: Tree.selected(modelData, Mail.view, root.one)
        dropTo: modelData.kind === "view" ? "" : modelData.id
        dropAccount: modelData.account
        onClicked: Mail.show(modelData.id)
    }

    Repeater {
        model: root.system
        Box {}
    }
    SideCaption {
        visible: root.captions && root.folders.length > 0
        text: "Folders"
    }
    Repeater {
        model: root.folders
        Box {}
    }
    SideCaption {
        visible: root.captions && root.labels.length > 0
        text: "Labels"
    }
    Repeater {
        model: root.labels
        Box {}
    }
}
