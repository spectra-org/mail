// The launcher's XDG activation token (`mailto:` from a browser): a window
// the running app maps later needs it, or the desktop keeps it behind the
// active one. Qt reads XDG_ACTIVATION_TOKEN when a window is shown or
// asked to activate and unsets it after use; QML has no way to set an
// environment variable, so this does.
#pragma once

#include <QObject>
#include <QString>
#include <QtQml/qqmlregistration.h>

class Activation : public QObject {
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON

public:
    // The token for the next window that is shown or raised; "" keeps what is there.
    Q_INVOKABLE void offer(const QString &token) const;
};
