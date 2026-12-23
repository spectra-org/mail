// The fonts litehtml asks for: the window's family (a mail's own fonts
// are rarely installed), a monospace one where the mail asks for it.
#pragma once

#include <QFont>
#include <QFontMetricsF>
#include <QString>

struct Font {
    QFont font;
    QFontMetricsF metrics;
    int ascent;
    int descent;
    unsigned decoration;
};

// faceName: the CSS font-family list; size in px; weight 100-900.
Font *makeFont(const QString &family, const char *faceName, int size, int weight, bool italic,
               unsigned decoration);
