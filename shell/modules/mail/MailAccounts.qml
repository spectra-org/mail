pragma Singleton

import QtQuick
import Quickshell
import "../../core"
import "../accounts/accounts.js" as Accounts

// Mail's accounts (the accounts kit's provider, as the other apps' have):
// every account from the state with the kit's fields (enabled, source,
// sync), the sign-in this window ran (`signin`), the last test (`check`)
// and the actions. Added accounts go to mail/accounts.json in the service,
// passwords to the keyring; nothing to the config.
Singleton {
    id: root

    readonly property var list: (MailLink.state.accounts ?? []).map(a => Object.assign({}, a, {
            enabled: a.status !== "off",
            source: a.managed ? "config" : "app",
            sync: {
                status: a.status === "connecting" ? "syncing" : ""
            }
        }))
    // The add / sign-in form's progress: {account, step: "checking" | "done" | "error", error}.
    property var signin: null
    property var check: null
    readonly property var problems: list.filter(a => a.enabled && (a.status === "sign_in" || a.status === "offline"))
    readonly property bool syncing: list.some(a => a.status === "connecting")
    // The sidebar row's word: "1 problem", "Connecting" or "".
    readonly property string note: problems.length > 0 ? (problems.length === 1 ? "1 problem" : problems.length + " problems") : syncing ? "Connecting" : ""

    function find(name: string): var {
        return list.find(a => a.name === name) ?? null;
    }

    // --- Actions --------------------------------------------------------------

    // Autodetect (M4): what an address needs. cb(found) or cb(null, error).
    function discover(address: string, cb: var): void {
        MailLink.request({
            type: "discover",
            address: address
        }, m => m.type === "found" ? cb(m.found, "") : cb(null, m.error ?? ""));
    }
    // A form's account as mail.toml has it, and its password.
    function split(form: var): var {
        const a = Object.assign({}, form);
        delete a.password;
        return a;
    }
    function run(name: string, msg: var, cb: var): void {
        signin = {
            account: name,
            step: "checking"
        };
        MailLink.request(msg, m => {
            const error = m.error ?? "";
            root.signin = {
                account: name,
                step: error === "" ? "done" : "error",
                error: error
            };
            cb?.({
                ok: error === "",
                error: error
            });
        });
    }
    // form: {name, kind, address, imap, smtp, username, password}; cb(reply).
    function add(form: var, cb: var): void {
        run(form.name, {
            type: "add_account",
            account: split(form),
            password: form.password ?? ""
        }, cb);
    }
    function login(name: string, form: var, cb: var): void {
        run(name, {
            type: "login_account",
            name: name,
            password: form.password ?? ""
        }, cb);
    }
    function logout(name: string): void {
        MailLink.request({
            type: "logout_account",
            name: name
        }, null);
    }
    function remove(name: string): void {
        MailLink.request({
            type: "remove_account",
            name: name
        }, null);
    }
    // The service checks in one go; nothing runs on to cancel.
    function cancel(): void {
        signin = null;
    }
    function syncAll(): void {
        Mail.sync();
    }
    function tested(name: string): var {
        return m => root.check = m.type === "checked" ? Object.assign({
                step: "done"
            }, m.check) : {
                account: name,
                step: "done",
                ok: false,
                problem: m.error === "offline" ? "no_service" : (m.error || "server")
            };
    }
    function test(form: var): void {
        const name = (form?.name ?? "").trim();
        check = {
            account: name,
            step: "checking"
        };
        MailLink.request({
            type: "test_account",
            account: split(form),
            name: name,
            password: form.password ?? ""
        }, tested(name));
    }
    function testAccount(name: string): void {
        check = {
            account: name,
            step: "checking"
        };
        MailLink.request({
            type: "test_account",
            name: name
        }, tested(name));
    }
    function checkLine(c: var, kind: string): var {
        return Accounts.checkLine(c, {
            server: kindName(kind),
            problems: {
                auth: kind === "proton" ? ["Bridge refused the password", "Use the Bridge password Proton Mail Bridge shows for this account, not your Proton password."] : ["Wrong user or password", "The server answered, but did not take them."],
                no_bridge: ["Proton Mail Bridge isn't running", "Start Bridge (or set [proton] bridge = \"run\") and sign in to it once."],
                no_password: ["No password given", ""],
                no_service: ["The mail service is not running", "It starts on use; try again in a moment."]
            }
        });
    }

    // --- Words ------------------------------------------------------------------

    function kindName(kind: string): string {
        return kind === "proton" ? "Proton Mail" : "IMAP";
    }
    function kindIcon(kind: string): string {
        return kind === "proton" ? "shield" : "mail";
    }
    function kindTertiary(kind: string): bool {
        return kind === "proton";
    }
    function errorText(kind: string): string {
        return Accounts.errorText(kind, {
            auth: "The server refused the password",
            no_bridge: "Proton Mail Bridge isn't running",
            not_keyring: "Signed in by a password file or command: change it in the config",
            connection: "Nothing answered at that address",
            not_found: "That account is gone",
            offline: "The mail service is not running"
        });
    }
    function authText(a: var): string {
        if (a?.auth === "file")
            return "Password file or command";
        return a?.kind === "proton" ? "Bridge password · keyring" : "User and password · keyring";
    }
    function needsSignIn(a: var): bool {
        return !!a && a.enabled !== false && a.auth !== "file" && a.login === "needed";
    }
    // The account's one state line: {text, tone, icon}.
    function stateOf(a: var): var {
        if (!a)
            return {
                text: "",
                tone: "",
                icon: ""
            };
        if (a.status === "off")
            return {
                text: "Off",
                tone: "",
                icon: "power_settings_new"
            };
        if (a.status === "sign_in")
            return {
                text: a.auth === "file" ? errorText(a.error ?? "") : "Sign in needed",
                tone: "warn",
                icon: "login"
            };
        if (a.status === "connecting")
            return {
                text: "Connecting…",
                tone: "primary",
                icon: "sync"
            };
        if (a.status === "offline")
            return {
                text: "Offline · " + errorText(a.error ?? ""),
                tone: "error",
                icon: "cloud_off"
            };
        return {
            text: a.unread > 0 ? a.unread + " unread" : "Up to date",
            tone: "",
            icon: ""
        };
    }
}
