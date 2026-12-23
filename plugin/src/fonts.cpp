#include "fonts.h"

#include <QFontDatabase>
#include <cmath>

static bool monospace(const QString &faces)
{
    const QString f = faces.toLower();
    return f.contains(QLatin1String("monospace")) || f.contains(QLatin1String("courier"))
           || f.contains(QLatin1String("consol")) || f.contains(QLatin1String("mono"));
}

Font *makeFont(const QString &family, const char *faceName, int size, int weight, bool italic,
               unsigned decoration)
{
    QFont f(family);
    if (monospace(QString::fromUtf8(faceName)))
        f = QFontDatabase::systemFont(QFontDatabase::FixedFont);
    f.setPixelSize(std::max(1, size));
    f.setWeight(QFont::Weight(std::clamp(weight, 100, 900)));
    f.setItalic(italic);
    // Underlines and strike-outs are the font's: litehtml leaves them to the container.
    f.setUnderline(decoration & 0x01);
    f.setStrikeOut(decoration & 0x02);
    f.setOverline(decoration & 0x04);
    f.setKerning(true);
    QFontMetricsF m(f);
    return new Font{f, m, int(std::ceil(m.ascent())), int(std::ceil(m.descent())), decoration};
}
