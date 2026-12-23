// Text selection over litehtml's drawn text (it has none of its own): the
// runs (words and spaces) as drawn, in document order, a hit test, and
// the selected text with line breaks where the lines change.
#pragma once

#include <QPointF>
#include <QRectF>
#include <QString>
#include <vector>

struct Font;

struct Run {
    QRectF box;
    QString text;
    const Font *font;
};

struct TextPos {
    int run = -1;
    int offset = 0;
    bool operator<(const TextPos &o) const { return run < o.run || (run == o.run && offset < o.offset); }
    bool operator==(const TextPos &o) const { return run == o.run && offset == o.offset; }
};

class Selection {
public:
    std::vector<Run> runs;
    TextPos anchor, focus;

    void clear() { anchor = focus = {}; }
    bool empty() const { return anchor.run < 0 || anchor == focus; }
    void all();
    void word(const QPointF &p);
    // The nearest place in the text to p (document coordinates).
    TextPos hit(const QPointF &p) const;
    // The selected part of run i as [from, to) characters; from == to: none.
    std::pair<int, int> span(int i) const;
    QString text() const;
    // The x of a character offset in a run, from its box's left.
    qreal advance(int run, int offset) const;
};
