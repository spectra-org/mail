pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../../../../modules/accounts/accounts.js" as Accounts
import "../../blocks"
import "../../accounts"
import "../.."
import ".."

// Adding a mail account, or signing one in again (the accounts kit's
// steps, M4 PA1): 1 the address (autodetect looks it up while you type:
// known providers, Thunderbird's ISPDB when on, the domain's autoconfig
// and SRV records), 2 the servers it found (to check or fill in) and the
// password, with Test connection. Proton (M12): 2 the Proton address and
// password, then what Bridge asks for (3 the two-factor code, 4 the
// mailbox password); Mail signs in through Bridge and keeps only the
// Bridge password Bridge gives it. The service signs in once before it
// keeps anything (the password to the keyring).
//   again:  an account to sign in again (null: a new one)
//   finished(name), cancelled()
AccountServiceAdd {
    id: root
    objectName: "mailAccountAdd"

    property var found: null
    property string foundFor: ""
    property string looking: ""
    property string lookError: ""
    readonly property string address: addressField.text.trim()
    readonly property bool addressOk: /^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(address)
    readonly property bool known: found !== null && foundFor === address
    readonly property string kind: again?.kind ?? found?.kind ?? "imap"
    readonly property bool proton: kind === "proton"
    readonly property var taken: MailAccounts.list.map(a => a.name)
    // The step Bridge asked for: "code" | "second_password" | "".
    property string protonStage: ""
    readonly property string protonUser: login.user.trim() || (again?.address ?? address)
    readonly property var signinNow: MailAccounts.signin?.account === name ? MailAccounts.signin : null
    onSigninNowChanged: {
        const s = signinNow?.step ?? "";
        if (!proton || !busy || (s !== "code" && s !== "second_password" && s !== "captcha"))
            return;
        busy = false;
        if (s === "captcha") {
            fail("captcha");
            return;
        }
        protonStage = s;
        protonSteps.clear();
        step = s === "code" ? 3 : 4;
        Qt.callLater(protonSteps.focusField);
    }
    // Back to the password, or away: Bridge drops the sign-in.
    onStepChanged: if (protonStage !== "" && step <= 2) {
        MailAccounts.abort(name);
        protonStage = "";
    }
    onCancelled: if (protonStage !== "")
        MailAccounts.abort(name)
    readonly property MailLoginNames names: MailLoginNames {
        login: login
        user: root.proton ? "Proton address" : "User name"
        password: root.proton ? "Proton password" : "Password"
    }

    function lookUp(): void {
        if (!addressOk || looking === address || (known && foundFor === address))
            return;
        looking = address;
        lookError = "";
        MailAccounts.discover(address, (f, err) => {
            if (root.looking !== root.address)
                return;
            root.looking = "";
            root.lookError = err;
            root.use(f);
        });
    }
    // What autodetect found for the address typed (also the gallery's).
    function use(f: var): void {
        found = f;
        foundFor = f ? address : "";
        if (f) {
            imapHost.text = f.imap?.host ?? "";
            imapPort.text = f.imap?.port ? String(f.imap.port) : "";
            smtpHost.text = f.smtp?.host ?? "";
            smtpPort.text = f.smtp?.port ? String(f.smtp.port) : "";
        }
    }
    function type(addr: string): void {
        addressField.text = addr;
    }
    Timer {
        id: lookSoon
        interval: 600
        onTriggered: root.lookUp()
    }

    service: MailAccounts
    step: again ? 2 : 1
    testStep: proton ? 0 : 2
    errorExtra: proton ? "proton" : ""
    lastStep: proton ? Math.max(step, 2) : 2
    name: again ? again.name : (nameField.text.trim() || address.split("@")[0].replace(/[^A-Za-z0-9._-]/g, ""))
    stepReady: step !== 1 || known
    formValues: proton ? ({
            kind: "proton",
            name: name,
            address: protonUser,
            password: login.password,
            stage: step >= 3 ? protonStage : "",
            code: protonSteps.code,
            second: protonSteps.second
        }) : ({
            kind: "imap",
            name: name,
            address: address,
            imap: {
                host: imapHost.text.trim(),
                port: parseInt(imapPort.text) || 993,
                security: found?.imap?.security ?? "tls"
            },
            smtp: {
                host: smtpHost.text.trim(),
                port: parseInt(smtpPort.text) || 465,
                security: found?.smtp?.security ?? "tls"
            },
            username: (login.user.trim() || found?.username || "") !== address ? (login.user.trim() || found?.username || "") : "",
            password: login.password
        })
    formKey: JSON.stringify([address, imapHost.text, imapPort.text, smtpHost.text, smtpPort.text, login.user, login.password, protonSteps.code, protonSteps.second])
    testable: proton || (imapHost.text.trim() !== "" && smtpHost.text.trim() !== "")
    // Proton's sign-in page: the vault offers the proton.me logins.
    fillPage: proton ? "https://account.proton.me" : imapHost.text.trim()
    fieldProblems: step === 1 ? {
        address: addressOk ? "" : "Give your mail address (you@example.org)",
        name: nameField.text.trim() === "" ? "" : Accounts.nameProblem(nameField.text, taken)
    } : step === 2 && !again && !proton ? {
        imap: imapHost.text.trim() === "" ? "Give the IMAP server" : "",
        smtp: smtpHost.text.trim() === "" ? "Give the SMTP server" : ""
    } : ({})
    labels: again ? [proton ? "Proton sign-in" : "Password"] : proton ? ["Address", "Proton sign-in", step === 4 ? "Mailbox password" : "Code"] : ["Address", "Servers and sign-in"]
    shownStep: Math.min(step, labels.length)
    title: again ? "Sign in to " + again.name + (again.login === "needed" ? "" : " again") : "Add a mail account"
    primaryText: step === 1 ? "Next" : again || proton ? "Sign in" : "Add"
    busyText: proton ? "Signing in to Proton through Bridge…" : "Signing in to check…"

    // 1 · The address.
    Column {
        visible: root.step === 1
        width: parent.width
        spacing: Look.space.md

        Row {
            width: parent.width
            spacing: Look.space.md

            AccountFormField {
                width: (parent.width - Look.space.md) * 2 / 3
                label: "Mail address"
                field: addressField
                problem: root.problemOf("address")
                showAll: root.showProblems
                Field {
                    id: addressField
                    width: parent.width
                    fill: Theme.surfaceContainerHighest
                    placeholder: "you@example.org"
                    onTextChanged: lookSoon.restart()
                }
            }
            AccountFormField {
                width: (parent.width - Look.space.md) / 3
                label: "Name"
                hint: "Shown in the sidebar"
                field: nameField
                problem: root.problemOf("name")
                showAll: root.showProblems
                Field {
                    id: nameField
                    width: parent.width
                    fill: Theme.surfaceContainerHighest
                    placeholder: root.address.split("@")[0] || "work"
                }
            }
        }
        Label {
            width: parent.width
            role: "body"
            wrapMode: Text.Wrap
            color: root.lookError !== "" ? Theme.error : Theme.onSurfaceVariant
            text: root.looking !== "" ? "Looking up " + root.looking.split("@")[1] + "…" : root.lookError !== "" ? MailAccounts.errorText(root.lookError) : root.known ? (root.proton ? "Proton Mail: through Proton Mail Bridge on this computer (a paid Proton plan)." : "Found " + (root.found.provider || root.found.imap?.host || "the servers") + (root.found.source === "guess" ? " (a guess: check the servers next)." : ".")) : "Mail looks up the servers from the address."
        }
    }

    // 2 · The servers and the password.
    Column {
        visible: root.step === 2
        width: parent.width
        spacing: Look.space.md

        Label {
            visible: !root.again && (root.found?.note ?? "") !== ""
            width: parent.width
            role: "body"
            wrapMode: Text.Wrap
            color: Theme.onSurfaceVariant
            text: root.found?.note ?? ""
        }
        Row {
            visible: !root.again && !root.proton
            width: parent.width
            spacing: Look.space.md

            AccountFormField {
                width: (parent.width - Look.space.md) * 3 / 4
                label: "IMAP server (incoming)"
                field: imapHost
                problem: root.problemOf("imap")
                showAll: root.showProblems
                Field {
                    id: imapHost
                    width: parent.width
                    fill: Theme.surfaceContainerHighest
                    placeholder: "imap.example.org"
                }
            }
            AccountFormField {
                width: (parent.width - Look.space.md) / 4
                label: "Port"
                Field {
                    id: imapPort
                    width: parent.width
                    fill: Theme.surfaceContainerHighest
                    placeholder: "993"
                }
            }
        }
        Row {
            visible: !root.again && !root.proton
            width: parent.width
            spacing: Look.space.md

            AccountFormField {
                width: (parent.width - Look.space.md) * 3 / 4
                label: "SMTP server (outgoing)"
                field: smtpHost
                problem: root.problemOf("smtp")
                showAll: root.showProblems
                Field {
                    id: smtpHost
                    width: parent.width
                    fill: Theme.surfaceContainerHighest
                    placeholder: "smtp.example.org"
                }
            }
            AccountFormField {
                width: (parent.width - Look.space.md) / 4
                label: "Port"
                Field {
                    id: smtpPort
                    width: parent.width
                    fill: Theme.surfaceContainerHighest
                    placeholder: "465"
                }
            }
        }
        AccountUserPass {
            id: login
            width: parent.width
            // Proton's shows when signing in again too: the vault types the
            // user, Tab, the password.
            userShown: root.proton || !root.again
            userLabel: root.proton ? "Proton address" : "User"
            // The kit's field can't be filled in from outside: what autodetect
            // found is the placeholder, and an empty field means it.
            userPlaceholder: root.proton ? (root.again?.address ?? root.address) : root.found?.username || root.address
            passLabel: root.proton ? "Proton password" : "Password"
            passHint: root.proton ? "Goes to Proton through Bridge; Mail never keeps it." : "Goes to the keyring, never to a file."
            fillUrl: root.fillPage
            fillApp: "Mail"
        }
        AccountTestRow {
            add: root
            width: parent.width
            rowShown: !root.again && root.step === 2 && !root.proton
            line: MailAccounts.checkLine(root.check, root.kind)
        }
    }

    // 3, 4 · What Bridge asks for (Proton).
    MailProtonSteps {
        id: protonSteps
        visible: root.step >= 3
        width: parent.width
        stage: root.protonStage
        onAccepted: root.next()
    }
}
