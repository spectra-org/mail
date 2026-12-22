pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../../accounts"
import "../.."
import ".."

// Mail's accounts page, as every Spectra app's (the accounts kit's
// AccountsPage): the accounts on the left with Add account at the list's
// foot, the selected one's detail or the add / sign-in steps on the right.
AccountsPage {
    id: root

    provider: MailAccounts
    addHint: "IMAP, Proton Mail"
    backSize: "md"
    listWidth: MailLook.accountList
    narrowAt: MailLook.accountsNarrow

    detail: Component {
        MailAccountDetail {
            account: root.account
            onSignInAgain: root.again = root.account?.name ?? ""
        }
    }
    add: Component {
        MailAccountAdd {
            again: root.again !== "" ? MailAccounts.find(root.again) : null
            onFinished: name => root.finished(name)
            onCancelled: root.cancelled()
        }
    }
}
