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
    // The add / sign-in form's progress: {account, step: "checking" | "done" |
    // "error", error}; Proton's sign-in (M12) also "code", "second_password"
    // or "captcha" (url) while it waits for the form.
    property var signin: null
    property var check: null
    readonly property var problems: list.filter(a => a.enabled && (a.status === "sign_in" || a.status === "offline"))
    readonly property bool syncing: list.some(a => a.status === "connecting")
    // The sidebar row's word: "1 problem", "Connecting" or "".
    readonly property string note: problems.length > 0 ? (problems.length === 1 ? "1 problem" : problems.length + " problems") : syncing ? "Connecting" : ""
    readonly property int pending: list.reduce((s, a) => s + (a.pending ?? 0), 0)
    // The sidebar foot's sync news (MB1a), only while something is wrong or
    // waiting: {text, icon, warn}; text "" when all is well.
    readonly property var news: {
        if (MailLink.live && !MailLink.connected)
            return {
                text: "The mail service isn't running",
                icon: "cloud_off",
                warn: true
            };
        const words = problems.map(a => a.name + (a.status === "sign_in" ? ": sign in again" : " offline"));
        if (pending > 0)
            words.push(pending + " waiting to go out");
        if (words.length > 0)
            return {
                text: words.join(" · "),
                icon: problems.length === 0 ? "schedule_send" : problems.some(a => a.status === "offline") ? "cloud_off" : "key",
                warn: problems.length > 0
            };
        return {
            text: syncing ? "Connecting…" : "",
            icon: "sync",
            warn: false
        };
    }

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
            if (m.type === "sign_in_step") {
                root.signin = {
                    account: name,
                    step: m.step,
                    url: m.url ?? ""
                };
                cb?.({
                    ok: true,
                    step: m.step
                });
                return;
            }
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
    // Proton signs in through Bridge in steps (M12): the Proton password,
    // then the form's `code` or `second` when Bridge asks (`stage`).
    function add(form: var, cb: var): void {
        if (form.kind === "proton")
            return proton(form.name, form, cb, split(form));
        run(form.name, {
            type: "add_account",
            account: split(form),
            password: form.password ?? ""
        }, cb);
    }
    function login(name: string, form: var, cb: var): void {
        if (form.kind === "proton")
            return proton(name, form, cb, null);
        run(name, {
            type: "login_account",
            name: name,
            password: form.password ?? ""
        }, cb);
    }
    function proton(name: string, form: var, cb: var, account: var): void {
        if (form.stage === "code" || form.stage === "second_password")
            return run(name, {
                type: "sign_in_answer",
                name: name,
                code: form.stage === "code" ? (form.code ?? "") : "",
                second_password: form.stage === "second_password" ? (form.second ?? "") : ""
            }, cb);
        if (account) {
            delete account.stage;
            delete account.code;
            delete account.second;
        }
        run(name, {
            type: "sign_in",
            account: account,
            name: account ? "" : name,
            password: form.password ?? ""
        }, cb);
    }
    // Leaves a Proton sign-in that waits for a code or a password.
    function abort(name: string): void {
        MailLink.request({
            type: "sign_in_abort",
            name: name
        }, null);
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
                auth: kind === "proton" ? ["Wrong Proton address or password", ""] : ["Wrong user or password", "The server answered, but did not take them."],
                no_bridge: ["Proton Mail Bridge isn't running", "Mail starts it with [proton] bridge = \"run\" (the default; Nix: programs.spectra.mail.proton.runBridge = true)."],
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
    // provider: "proton" for its words (the add form's errorExtra).
    function errorText(kind: string, provider: var): string {
        return Accounts.errorText(kind, {
            auth: provider === "proton" ? "Wrong Proton address or password" : "The server refused the password",
            no_bridge: "Proton Mail Bridge isn't there: Mail starts it with [proton] bridge = \"run\" (Nix: programs.spectra.mail.proton.runBridge = true)",
            code: "That code didn't work: try the current one",
            second_password: "Wrong mailbox password",
            free_plan: "Bridge needs a paid Proton plan",
            security_key: "This account signs in with a security key only: Mail can't use one yet",
            no_keychain: "Bridge found no keyring to keep its keys in (a Secret Service, e.g. GNOME Keyring or KeePassXC)",
            busy: "Bridge's own window is open: close it, then try again",
            bridge_cert: "Bridge didn't hand over its certificate: try again; if it stays, restart Bridge (systemctl --user restart spectra-mail-bridge)",
            captcha: "Proton wants a human check first: sign in once at account.proton.me in a browser, then try again here",
            not_started: "That sign-in ran out: start again",
            keyring_locked: "Waiting for the keyring to unlock",
            not_keyring: "Signed in by a password file or command: change it in the config",
            connection: "Nothing answered at that address",
            not_found: "That account is gone",
            offline: "The mail service is not running"
        });
    }
    function authText(a: var): string {
        if (a?.auth === "file")
            return "Password file or command";
        return a?.kind === "proton" ? "Proton through Bridge · keyring" : "User and password · keyring";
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
