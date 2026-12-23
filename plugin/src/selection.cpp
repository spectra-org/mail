#include "selection.h"

#include "fonts.h"

#include <QRegularExpression>
#include <QTextBoundaryFinder>
#include <cmath>
#include <limits>

void Selection::all()
{
    if (runs.empty())
        return;
    anchor = {0, 0};
    focus = {int(runs.size()) - 1, int(runs.back().text.size())};
}

qreal Selection::advance(int run, int offset) const
{
    const Run &r = runs[run];
    return r.font ? r.font->metrics.horizontalAdvance(r.text.left(offset)) : 0;
}

TextPos Selection::hit(const QPointF &p) const
{
    // The run on the nearest line (vertical distance first), then the
    // nearest in it; inside a run the nearest grapheme boundary.
    int best = -1;
    qreal bestDy = std::numeric_limits<qreal>::max(), bestDx = bestDy;
    for (int i = 0; i < int(runs.size()); ++i) {
        const QRectF &b = runs[i].box;
        const qreal dy = p.y() < b.top() ? b.top() - p.y() : p.y() > b.bottom() ? p.y() - b.bottom() : 0;
        const qreal dx = p.x() < b.left() ? b.left() - p.x() : p.x() > b.right() ? p.x() - b.right() : 0;
        if (dy < bestDy - 0.5 || (std::abs(dy - bestDy) <= 0.5 && dx < bestDx)) {
            best = i;
            bestDy = dy;
            bestDx = dx;
        }
    }
    if (best < 0)
        return {};
    const Run &r = runs[best];
    const qreal x = p.x() - r.box.left();
    QTextBoundaryFinder f(QTextBoundaryFinder::Grapheme, r.text);
    int prev = 0;
    qreal prevX = 0;
    for (int at = f.toNextBoundary(); at > 0; at = f.toNextBoundary()) {
        const qreal ax = advance(best, at);
        if (ax >= x)
            return {best, x - prevX < ax - x ? prev : at};
        prev = at;
        prevX = ax;
    }
    return {best, int(r.text.size())};
}

void Selection::word(const QPointF &p)
{
    const TextPos t = hit(p);
    if (t.run < 0)
        return;
    anchor = {t.run, 0};
    focus = {t.run, int(runs[t.run].text.size())};
}

std::pair<int, int> Selection::span(int i) const
{
    if (empty())
        return {0, 0};
    const TextPos a = std::min(anchor, focus), b = std::max(anchor, focus);
    if (i < a.run || i > b.run)
        return {0, 0};
    const int len = int(runs[i].text.size());
    return {i == a.run ? a.offset : 0, i == b.run ? b.offset : len};
}

QString Selection::text() const
{
    QString out;
    const Run *prev = nullptr;
    for (int i = 0; i < int(runs.size()); ++i) {
        const auto [from, to] = span(i);
        if (from >= to)
            continue;
        const Run &r = runs[i];
        if (prev) {
            // A new line where the run starts below the last one's middle;
            // a space where litehtml left a gap without a space run.
            if (r.box.top() >= prev->box.center().y())
                out += r.box.top() > prev->box.bottom() + prev->box.height() * 0.6 ? QStringLiteral("\n\n")
                                                                                  : QStringLiteral("\n");
            else if (r.box.left() > prev->box.right() + 1 && !out.endsWith(u' ') && !r.text.startsWith(u' '))
                out += u' ';
        }
        out += r.text.mid(from, to - from);
        prev = &r;
    }
    // No spaces at the ends of lines.
    static const QRegularExpression trailing(QStringLiteral("[ \\t]+(?=\\n|$)"));
    return out.replace(trailing, QString());
}
