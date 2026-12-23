// HtmlView (M15): a mail's HTML laid out by litehtml at the item's width
// and drawn on QPainter. The HTML comes sanitised from the service (M9):
// no scripts (litehtml has none), remote content already held back; this
// item draws only data: pictures and loads nothing. Links are a signal
// (the window opens them on a click); text selects with the mouse,
// Ctrl+A and Ctrl+C. A layout wider than the item (a fixed column the
// pane cannot hold) is drawn scaled down, never clipped.
#pragma once

#include "container.h"

#include <QColor>
#include <QQuickPaintedItem>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>
#include <memory>

class HtmlView : public QQuickPaintedItem {
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString html READ html WRITE setHtml NOTIFY htmlChanged)
    Q_PROPERTY(QString fontFamily READ fontFamily WRITE setFontFamily NOTIFY fontChanged)
    Q_PROPERTY(int baseFontSize READ baseFontSize WRITE setBaseFontSize NOTIFY fontChanged)
    // The text colour where the mail sets none.
    Q_PROPERTY(QColor textColor READ textColor WRITE setTextColor NOTIFY fontChanged)
    Q_PROPERTY(QColor selectionColor READ selectionColor WRITE setSelectionColor NOTIFY selectionColorsChanged)
    Q_PROPERTY(QColor selectedTextColor READ selectedTextColor WRITE setSelectedTextColor NOTIFY
                   selectionColorsChanged)
    // The laid-out height at the item's width (scaled with it), and the
    // width the layout needs (more than the item's: drawn scaled down).
    Q_PROPERTY(qreal contentHeight READ contentHeight NOTIFY layoutChanged)
    Q_PROPERTY(qreal contentWidth READ contentWidth NOTIFY layoutChanged)
    Q_PROPERTY(QString hoveredLink READ hoveredLink NOTIFY hoveredLinkChanged)
    Q_PROPERTY(QString selectedText READ selectedText NOTIFY selectionChanged)

public:
    explicit HtmlView(QQuickItem *parent = nullptr);
    ~HtmlView() override;

    QString html() const { return m_html; }
    void setHtml(const QString &h);
    QString fontFamily() const { return m_c.family; }
    void setFontFamily(const QString &f);
    int baseFontSize() const { return m_c.fontSize; }
    void setBaseFontSize(int s);
    QColor textColor() const { return m_textColor; }
    void setTextColor(const QColor &c);
    QColor selectionColor() const { return m_c.selectionColor; }
    void setSelectionColor(const QColor &c);
    QColor selectedTextColor() const { return m_c.selectedTextColor; }
    void setSelectedTextColor(const QColor &c);
    qreal contentHeight() const { return m_height * m_scale; }
    qreal contentWidth() const { return m_width; }
    QString hoveredLink() const { return m_hovered; }
    QString selectedText() const { return m_c.selection.text(); }

    Q_INVOKABLE void selectAll();
    Q_INVOKABLE void clearSelection();
    Q_INVOKABLE void copy();
    // For the probe: the layout's numbers (report.cpp).
    Q_INVOKABLE QVariantMap report() const;

    void paint(QPainter *painter) override;

signals:
    void htmlChanged();
    void fontChanged();
    void selectionColorsChanged();
    void layoutChanged();
    void hoveredLinkChanged();
    void selectionChanged();
    void linkActivated(const QString &link);

protected:
    void geometryChange(const QRectF &n, const QRectF &o) override;
    void componentComplete() override;
    void updatePolish() override;
    void mousePressEvent(QMouseEvent *e) override;
    void mouseMoveEvent(QMouseEvent *e) override;
    void mouseReleaseEvent(QMouseEvent *e) override;
    void mouseDoubleClickEvent(QMouseEvent *e) override;
    void hoverMoveEvent(QHoverEvent *e) override;
    void hoverLeaveEvent(QHoverEvent *e) override;
    void keyPressEvent(QKeyEvent *e) override;

private:
    Container m_c;
    std::shared_ptr<litehtml::document> m_doc;
    QString m_html;
    QColor m_textColor{Qt::black};
    QString m_hovered;
    qreal m_scale = 1;
    int m_width = 0, m_height = 0, m_laidOut = -1;
    QPointF m_press;
    bool m_dragging = false;
    // A property changed: the mail is parsed again once, before the next
    // frame (or when read), not once per property.
    bool m_pending = false;

    void reload();
    void flush();
    void load();
    void layout();
    QPointF toDoc(const QPointF &p) const { return p / m_scale; }
    void setHovered(const QString &h);
};
