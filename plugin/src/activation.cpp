#include "activation.h"

void Activation::offer(const QString &token) const
{
    if (!token.isEmpty())
        qputenv("XDG_ACTIVATION_TOKEN", token.toUtf8());
}
