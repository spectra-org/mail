pragma ComponentBehavior: Bound

import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import "tree.js" as Tree

// One account's mailboxes in Proton's order (SB1a), then its folders
// (folder glyphs in their colour, each under its parent) and labels
// (colour dots), each with its count; drop targets for dragged mail
// (DD2). Your folders and labels carry FM1a's hover menu (M24): New
// folder inside, Rename in place, Delete with a confirm under the row;
// the captions a `+` for a new one.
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
    readonly property var caps: MailBoxes.caps(account)
    readonly property var making: MailBoxes.making && MailBoxes.making.account === account ? MailBoxes.making : null

    spacing: 2

    component Box: Column {
        id: box
        required property var modelData
        readonly property bool tag: modelData.kind === "tag"
        readonly property int depth: tag ? 0 : Tree.depth(modelData, root.folders)
        readonly property int inset: root.indent + depth * Look.space.lg
        readonly property bool mine: root.parts.indexOf("system") >= 0 && MailBoxes.editable(modelData)
        readonly property color colour: MailLook.folderColor(MailBoxes.leaf(modelData))
        width: root.width
        spacing: 2

        SideItem {
            visible: MailBoxes.renaming !== box.modelData.id
            objectName: "box:" + box.modelData.id
            width: root.width
            indent: box.inset
            icon: box.tag ? "" : MailLook.roleIcon(box.modelData.role, box.modelData.kind)
            dot: box.tag ? box.colour : "transparent"
            tint: !box.tag && Tree.own(box.modelData) ? box.colour : "transparent"
            text: Tree.own(box.modelData) ? MailBoxes.leaf(box.modelData) : box.modelData.name
            count: Tree.count(box.modelData)
            accent: box.modelData.role === "inbox"
            selected: Tree.selected(box.modelData, Mail.view, root.one)
            dropTo: box.modelData.kind === "view" ? "" : box.modelData.id
            dropAccount: box.modelData.account
            action: box.mine ? "more_horiz" : ""
            actionShown: MailBoxes.menuBox?.id === box.modelData.id
            onClicked: Mail.show(box.modelData.id)
            onActed: b => MailBoxes.openMenu(box.modelData, b)
        }
        Loader {
            active: MailBoxes.renaming === box.modelData.id
            visible: active
            width: root.width
            sourceComponent: BoxField {
                indent: box.inset
                icon: box.tag ? "" : "folder"
                dot: box.colour
                text: MailBoxes.leaf(box.modelData)
                placeholder: "Name"
                onDone: name => MailBoxes.rename(box.modelData.id, name)
                onCancelled: MailBoxes.cancel()
            }
        }
        Loader {
            active: MailBoxes.deleting === box.modelData.id
            visible: active
            width: root.width
            sourceComponent: BoxConfirm {
                box: box.modelData
                indent: box.inset
            }
        }
        Loader {
            active: !!root.making && root.making.parent === box.modelData.id
            visible: active
            width: root.width
            sourceComponent: BoxField {
                indent: box.inset + Look.space.lg
                icon: "folder"
                placeholder: "New folder"
                onDone: name => MailBoxes.create(root.account, "folder", box.modelData.id, name, [])
                onCancelled: MailBoxes.cancel()
            }
        }
    }

    // A caption with a `+` for a new folder or label at the top.
    component Caption: Item {
        id: cap
        property string text: ""
        property string kind: ""
        readonly property bool can: root.parts.indexOf("system") >= 0 && (kind === "tag" ? root.caps.labels : root.caps.folders)
        width: root.width
        height: label.height
        SideCaption {
            id: label
            text: cap.text
        }
        HoverHandler {
            id: hover
        }
        IconButton {
            visible: cap.can && (hover.hovered || hovered)
            anchors.right: parent.right
            anchors.rightMargin: Look.space.xs
            anchors.bottom: parent.bottom
            width: Look.control.sm - Look.space.xs
            height: width
            kind: "plain"
            icon: cap.kind === "tag" ? "new_label" : "create_new_folder"
            iconSize: Look.icon.md
            accessibleName: cap.kind === "tag" ? "New label" : "New folder"
            onClicked: MailBoxes.startMaking(root.account, cap.kind, "")
        }
    }

    component NewField: Loader {
        id: nf
        property string kind: ""
        active: !!root.making && root.making.parent === "" && root.making.kind === kind
        visible: active
        width: root.width
        sourceComponent: BoxField {
            indent: root.indent
            icon: nf.kind === "tag" ? "" : "folder"
            dot: Theme.outline
            placeholder: nf.kind === "tag" ? "New label" : "New folder"
            onDone: name => MailBoxes.create(root.account, nf.kind, "", name, [])
            onCancelled: MailBoxes.cancel()
        }
    }

    Repeater {
        model: root.system
        Box {}
    }
    Caption {
        visible: root.captions && (root.folders.length > 0 || can)
        text: "Folders"
        kind: "folder"
    }
    Repeater {
        model: root.folders
        Box {}
    }
    NewField {
        kind: "folder"
    }
    Caption {
        visible: root.captions && (root.labels.length > 0 || can)
        text: "Labels"
        kind: "tag"
    }
    Repeater {
        model: root.labels
        Box {}
    }
    NewField {
        kind: "tag"
    }
}
