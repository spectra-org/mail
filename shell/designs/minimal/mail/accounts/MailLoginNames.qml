import QtQuick

// Names the kit's user and password fields (AccountUserPass: objectName
// "user", "password") for screen readers and the vault's autofill, which
// reads the accessibility tree; the kit's Field has no name of its own.
//   login: the AccountUserPass; user, password: the names
QtObject {
    id: root

    property Item login: null
    property string user: "User name"
    property string password: "Password"
    property Item userInput: null
    property Item passInput: null

    function childNamed(item: Item, n: string): Item {
        for (const c of item.children) {
            if (c.objectName === n)
                return c;
            const d = childNamed(c, n);
            if (d)
                return d;
        }
        return null;
    }
    function find(): void {
        if (!login)
            return;
        userInput = childNamed(login, "user")?.input ?? null;
        passInput = childNamed(login, "password")?.input ?? null;
    }
    onLoginChanged: find()
    Component.onCompleted: find()

    readonly property Binding _user: Binding {
        target: root.userInput
        property: "Accessible.name"
        value: root.user
    }
    readonly property Binding _pass: Binding {
        target: root.passInput
        property: "Accessible.name"
        value: root.password
    }
}
