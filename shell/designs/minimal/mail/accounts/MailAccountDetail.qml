pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../../blocks"
import "../../accounts"
import "../.."
import ".."

// The selected mail account on the accounts kit's frame: its problem first
// with the fix (Sign in, Try again), Sync now, the facts (address and
// aliases, server, sign-in, where it comes from; a config account's are
// locked: change them there), its settings (the spellcheck language,
// remembered here, M7), Test connection, then Sign in, Sign out or Remove.
//   account: a MailAccounts.list entry
//   signInAgain(): the sign-in steps for it
Item {
    id: root

    property var account: null
    readonly property var e: account ?? ({})
    readonly property var line: MailAccounts.stateOf(e)
    readonly property bool managed: e.source === "config"
    readonly property bool signIn: MailAccounts.needsSignIn(e)
    readonly property bool busy: e.status === "connecting"
    readonly property bool hidden: MailLink.state.sharing === true

    signal signInAgain

    AccountDetailFrame {
        id: frame
        anchors.fill: parent
        account: root.account
        icon: MailAccounts.kindIcon(root.e.kind ?? "")
        tertiary: MailAccounts.kindTertiary(root.e.kind ?? "")
        subtitle: MailAccounts.kindName(root.e.kind ?? "") + (root.e.host && !root.hidden ? " · " + root.e.host : "")

        problem: root.e.enabled !== false && (root.signIn || root.e.status === "sign_in" || root.e.status === "offline")
        offline: root.e.status === "offline"
        problemText: root.signIn ? (root.e.kind === "proton" ? "Bridge refused the stored password, or there is none. Sign in with the Bridge password Bridge shows for this account." : "The server refused the stored password, or there is none. Sign in again.") : frame.offline ? "Offline: " + MailAccounts.errorText(root.e.error ?? "") + ". The cached mail is shown; it is tried again by itself." : root.line.text
        fixIcon: root.signIn ? "login" : "refresh"
        fixText: root.signIn ? (root.e.login === "needed" ? "Sign in" : "Sign in again") : "Try again"
        onFix: root.signIn ? root.signInAgain() : Mail.sync(root.e.name)
        onSignInAgain: root.signInAgain()

        checking: MailAccounts.check?.step === "checking" && MailAccounts.check?.account === root.e.name
        checkLine: MailAccounts.check?.account === root.e.name ? MailAccounts.checkLine(MailAccounts.check, root.e.kind ?? "") : null
        onTest: MailAccounts.testAccount(root.e.name)
        onSignOut: MailAccounts.logout(root.e.name)
        onRemove: MailAccounts.remove(root.e.name)

        AccountSyncRow {
            width: parent.width
            syncing: root.busy
            text: root.busy ? "Connecting…" : root.line.text + ((root.e.pending ?? 0) > 0 ? " · " + root.e.pending + " waiting to go out" : "")
            showButton: root.e.enabled !== false && !root.busy
            onSyncNow: Mail.sync(root.e.name)
        }

        AccountFacts {
            width: parent.width
            keyWidth: MailLook.accountKey
            facts: [["Address", root.hidden ? "hidden while sharing" : (root.e.identities ?? [root.e.address]).join(", "), root.managed], ["Server", root.hidden ? "hidden while sharing" : root.e.kind === "proton" ? "Proton Mail Bridge on this computer" : (root.e.host || "none"), root.managed], ["Sign-in", MailAccounts.authText(root.e), root.managed && root.e.auth === "file"], ["From", root.managed ? "Managed by the config (change it there)" : "Added in the app", root.managed]]
        }

        AccountFormField {
            width: Math.min(parent.width, 320)
            label: "Spellcheck language"
            hint: "Remembered for this account's drafts (e.g. en_GB, de_DE)."
            Field {
                width: parent.width
                fill: Theme.surfaceContainerHighest
                icon: "spellcheck"
                placeholder: "en_GB"
                text: root.e.spellcheck ?? ""
                onAccepted: Mail.setPref("spellcheck:" + root.e.name, text.trim() === "" ? null : text.trim())
            }
        }
    }
}
