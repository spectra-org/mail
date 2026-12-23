#include "htmlview.h"

#include <QClipboard>
#include <QCursor>
#include <QGuiApplication>
#include <QKeyEvent>
#include <QMouseEvent>
#include <QPainter>

HtmlView::HtmlView(QQuickItem *parent) : QQuickPaintedItem(parent)
{
    setAcceptedMouseButtons(Qt::LeftButton);
    setAcceptHoverEvents(true);
    setFlag(ItemIsFocusScope, false);
    setActiveFocusOnTab(false);
    setAntialiasing(true);
}

HtmlView::~HtmlView()
{
    // The document's fonts go back to the container: before it goes.
    m_doc.reset();
}

void HtmlView::setHtml(const QString &h)
{
    if (h == m_html)
        return;
    m_html = h;
    emit htmlChanged();
    reload();
}

void HtmlView::setFontFamily(const QString &f)
{
    if (f == m_c.family || f.isEmpty())
        return;
    m_c.family = f;
    emit fontChanged();
    reload();
}

void HtmlView::setBaseFontSize(int s)
{
    if (s == m_c.fontSize || s <= 0)
        return;
    m_c.fontSize = s;
    emit fontChanged();
    reload();
}

void HtmlView::setTextColor(const QColor &c)
{
    if (c == m_textColor)
        return;
    m_textColor = c;
    emit fontChanged();
    reload();
}

void HtmlView::setSelectionColor(const QColor &c)
{
    m_c.selectionColor = c;
    emit selectionColorsChanged();
    update();
}

void HtmlView::setSelectedTextColor(const QColor &c)
{
    m_c.selectedTextColor = c;
    emit selectionColorsChanged();
    update();
}

// Several properties change together (a new mail: its HTML and its ink):
// one parse for all, before the next frame or when something reads it.
void HtmlView::reload()
{
    m_pending = true;
    polish();
}

void HtmlView::flush()
{
    if (m_pending && isComponentComplete())
        load();
}

void HtmlView::componentComplete()
{
    QQuickPaintedItem::componentComplete();
    flush();
}

void HtmlView::updatePolish()
{
    flush();
}

void HtmlView::load()
{
    m_pending = false;
    m_doc.reset();
    m_c.images.clear();
    m_c.selection.clear();
    m_laidOut = -1;
    if (!m_html.isEmpty()) {
        // Below the mail's own styles: its text colour where it sets none;
        // no page margin (the window pads the card).
        const std::string master = std::string(litehtml::master_css) + "\nhtml { color: "
                                   + m_textColor.name().toStdString() + "; }\nbody { margin: 0; }\n";
        m_doc = litehtml::document::createFromString(m_html.toUtf8().constData(), &m_c, master.c_str());
    }
    layout();
    emit selectionChanged();
}

void HtmlView::geometryChange(const QRectF &n, const QRectF &o)
{
    QQuickPaintedItem::geometryChange(n, o);
    if (m_pending)
        flush();
    else if (n.width() != o.width())
        layout();
}

void HtmlView::layout()
{
    const int w = int(width());
    if (!m_doc || w <= 0) {
        if (m_height || m_width) {
            m_height = m_width = 0;
            setImplicitHeight(0);
            emit layoutChanged();
        }
        return;
    }
    if (w == m_laidOut)
        return;
    m_laidOut = w;
    m_c.clientWidth = w;
    m_doc->render(w);
    m_width = std::max(m_doc->width(), w);
    m_height = m_doc->height();
    m_scale = m_width > w ? qreal(w) / m_width : 1;
    m_c.collect(m_doc->root());
    m_c.selection.clear();
    setImplicitHeight(contentHeight());
    emit layoutChanged();
    update();
}

void HtmlView::paint(QPainter *p)
{
    if (!m_doc)
        return;
    p->save();
    p->setRenderHint(QPainter::TextAntialiasing);
    p->scale(m_scale, m_scale);
    // Everything (litehtml needs a clip):.
    const litehtml::position all(0, 0, m_width, m_height);
    m_doc->draw(reinterpret_cast<litehtml::uint_ptr>(p), 0, 0, &all);
    p->restore();
}

void HtmlView::selectAll()
{
    flush();
    m_c.selection.all();
    emit selectionChanged();
    update();
}

void HtmlView::clearSelection()
{
    if (m_c.selection.empty())
        return;
    m_c.selection.clear();
    emit selectionChanged();
    update();
}

void HtmlView::copy()
{
    flush();
    const QString t = m_c.selection.text();
    if (!t.isEmpty())
        QGuiApplication::clipboard()->setText(t);
}

void HtmlView::mousePressEvent(QMouseEvent *e)
{
    forceActiveFocus(Qt::MouseFocusReason);
    m_press = e->position();
    m_dragging = false;
    const QPointF d = toDoc(e->position());
    m_c.selection.anchor = m_c.selection.focus = m_c.selection.hit(d);
    if (m_doc) {
        litehtml::position::vector boxes;
        m_doc->on_lbutton_down(int(d.x()), int(d.y()), int(d.x()), int(d.y()), boxes);
    }
    emit selectionChanged();
    update();
    e->accept();
}

void HtmlView::mouseMoveEvent(QMouseEvent *e)
{
    if ((e->position() - m_press).manhattanLength() > 4)
        m_dragging = true;
    if (!m_dragging)
        return;
    m_c.selection.focus = m_c.selection.hit(toDoc(e->position()));
    emit selectionChanged();
    update();
}

void HtmlView::mouseReleaseEvent(QMouseEvent *e)
{
    const QPointF d = toDoc(e->position());
    m_c.clicked.clear();
    if (m_doc) {
        litehtml::position::vector boxes;
        m_doc->on_lbutton_up(int(d.x()), int(d.y()), int(d.x()), int(d.y()), boxes);
    }
    // A link opens on a click, never at the end of a drag.
    if (!m_dragging && !m_c.clicked.isEmpty())
        emit linkActivated(m_c.clicked);
    m_dragging = false;
}

void HtmlView::mouseDoubleClickEvent(QMouseEvent *e)
{
    m_c.selection.word(toDoc(e->position()));
    m_dragging = true; // no link from the second click
    emit selectionChanged();
    update();
}

static QString hrefAt(const litehtml::element::const_ptr &el)
{
    for (auto e = el; e; e = e->parent()) {
        if (e->get_tagName() && std::string_view(e->get_tagName()) == "a") {
            const char *h = e->get_attr("href");
            return h ? QString::fromUtf8(h) : QString();
        }
    }
    return {};
}

void HtmlView::hoverMoveEvent(QHoverEvent *e)
{
    if (!m_doc)
        return;
    const QPointF d = toDoc(e->position());
    litehtml::position::vector boxes;
    m_doc->on_mouse_over(int(d.x()), int(d.y()), int(d.x()), int(d.y()), boxes);
    setHovered(hrefAt(m_doc->get_over_element()));
}

void HtmlView::hoverLeaveEvent(QHoverEvent *)
{
    if (m_doc) {
        litehtml::position::vector boxes;
        m_doc->on_mouse_leave(boxes);
    }
    setHovered({});
}

void HtmlView::setHovered(const QString &h)
{
    if (h == m_hovered)
        return;
    m_hovered = h;
    setCursor(h.isEmpty() ? Qt::IBeamCursor : Qt::PointingHandCursor);
    emit hoveredLinkChanged();
}

void HtmlView::keyPressEvent(QKeyEvent *e)
{
    if (e->matches(QKeySequence::Copy)) {
        copy();
        e->accept();
    } else if (e->matches(QKeySequence::SelectAll)) {
        selectAll();
        e->accept();
    } else {
        e->ignore();
    }
}
