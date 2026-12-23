// HtmlView::report(): the layout in numbers, for the probe (M15): the
// narrowest block that holds a sentence or more, the widths, the height.
#include "htmlview.h"

#include <QVariantList>
#include <functional>

using namespace litehtml;

// The text a block shows itself: its inline children's, not its nested blocks'.
static void ownText(const element::ptr &el, std::string &out)
{
    for (const auto &c : el->children()) {
        if (c->is_text()) {
            c->get_text(out);
        } else if (c->css().get_display() == display_inline) {
            ownText(c, out);
        }
    }
}

static bool isBlock(const element::ptr &el)
{
    switch (el->css().get_display()) {
    case display_block:
    case display_list_item:
    case display_table_cell:
    case display_inline_block:
    case display_flex:
        return true;
    default:
        return false;
    }
}

QVariantMap HtmlView::report() const
{
    QVariantMap r;
    r[QStringLiteral("width")] = width();
    r[QStringLiteral("contentWidth")] = m_width;
    r[QStringLiteral("contentHeight")] = contentHeight();
    r[QStringLiteral("scale")] = m_scale;
    r[QStringLiteral("runs")] = int(m_c.selection.runs.size());
    int narrowest = -1;
    qreal right = 0, low = 0;
    for (const auto &run : m_c.selection.runs) {
        right = std::max(right, run.box.right());
        low = std::max(low, run.box.bottom());
    }
    r[QStringLiteral("textRight")] = right;
    r[QStringLiteral("textBottom")] = low * m_scale;
    QVariantList narrow;
    if (m_doc) {
        std::function<void(const element::ptr &)> walk = [&](const element::ptr &el) {
            if (el->css().get_display() == display_none)
                return;
            if (isBlock(el)) {
                std::string t;
                ownText(el, t);
                const QString text = QString::fromUtf8(t.c_str()).simplified();
                if (text.size() >= 40) {
                    const int w = el->get_placement().width;
                    if (narrowest < 0 || w < narrowest)
                        narrowest = w;
                    if (w < 200)
                        narrow.append(QStringLiteral("%1 px: %2").arg(w).arg(text.left(40)));
                }
            }
            for (const auto &c : el->children())
                walk(c);
        };
        walk(m_doc->root());
    }
    r[QStringLiteral("narrowestTextBlock")] = narrowest;
    r[QStringLiteral("narrow")] = narrow;
    return r;
}
