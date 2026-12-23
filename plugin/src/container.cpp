#include "container.h"

#include "fonts.h"

#include <QPainter>
#include <QPainterPath>
#include <functional>

static QPainter *painterOf(litehtml::uint_ptr hdc) { return reinterpret_cast<QPainter *>(hdc); }
static const Font *fontOf(litehtml::uint_ptr h) { return reinterpret_cast<const Font *>(h); }
static QColor colourOf(const litehtml::web_color &c) { return QColor(c.red, c.green, c.blue, c.alpha); }
static QRectF rectOf(const litehtml::position &p) { return QRectF(p.x, p.y, p.width, p.height); }

// A rectangle with CSS corner radii (each corner its own x and y).
static QPainterPath rounded(const QRectF &r, const litehtml::border_radiuses &b)
{
    QPainterPath path;
    if (!b.top_left_x && !b.top_right_x && !b.bottom_left_x && !b.bottom_right_x) {
        path.addRect(r);
        return path;
    }
    path.moveTo(r.left() + b.top_left_x, r.top());
    path.lineTo(r.right() - b.top_right_x, r.top());
    path.arcTo(r.right() - 2 * b.top_right_x, r.top(), 2 * b.top_right_x, 2 * b.top_right_y, 90, -90);
    path.lineTo(r.right(), r.bottom() - b.bottom_right_y);
    path.arcTo(r.right() - 2 * b.bottom_right_x, r.bottom() - 2 * b.bottom_right_y, 2 * b.bottom_right_x,
               2 * b.bottom_right_y, 0, -90);
    path.lineTo(r.left() + b.bottom_left_x, r.bottom());
    path.arcTo(r.left(), r.bottom() - 2 * b.bottom_left_y, 2 * b.bottom_left_x, 2 * b.bottom_left_y, 270, -90);
    path.lineTo(r.left(), r.top() + b.top_left_y);
    path.arcTo(r.left(), r.top(), 2 * b.top_left_x, 2 * b.top_left_y, 180, -90);
    path.closeSubpath();
    return path;
}

litehtml::uint_ptr Container::create_font(const char *faceName, int size, int weight, litehtml::font_style italic,
                                          unsigned int decoration, litehtml::font_metrics *fm)
{
    Font *f = makeFont(family, faceName, size, weight, italic == litehtml::font_style_italic, decoration);
    if (fm) {
        fm->ascent = f->ascent;
        fm->descent = f->descent;
        fm->height = f->ascent + f->descent;
        fm->x_height = int(f->metrics.xHeight());
        // Spaces drawn too: a selection covers them.
        fm->draw_spaces = true;
    }
    return reinterpret_cast<litehtml::uint_ptr>(f);
}

void Container::delete_font(litehtml::uint_ptr hFont) { delete fontOf(hFont); }

int Container::text_width(const char *text, litehtml::uint_ptr hFont)
{
    return int(std::ceil(fontOf(hFont)->metrics.horizontalAdvance(QString::fromUtf8(text))));
}

const char *Container::get_default_font_name() const
{
    const_cast<Container *>(this)->m_familyUtf8 = family.toStdString();
    return m_familyUtf8.c_str();
}

void Container::draw_text(litehtml::uint_ptr hdc, const char *text, litehtml::uint_ptr hFont,
                          litehtml::web_color color, const litehtml::position &pos)
{
    const Font *f = fontOf(hFont);
    const QString s = QString::fromUtf8(text);
    QPainter *p = painterOf(hdc);
    const auto at = m_runAt.find(qint64(pos.x) << 32 | quint32(pos.y));
    const int index = at == m_runAt.end() ? -1 : at->second;
    if (!p)
        return;
    p->save();
    clip(p);
    p->setFont(f->font);
    const QPointF base(pos.x, pos.bottom() - f->descent);
    const auto [from, to] = index >= 0 ? selection.span(index) : std::pair{0, 0};
    p->setPen(colourOf(color));
    p->drawText(base, s);
    if (from < to) {
        const qreal x0 = f->metrics.horizontalAdvance(s.left(from));
        const qreal x1 = f->metrics.horizontalAdvance(s.left(to));
        const QRectF band(pos.x + x0, pos.y, x1 - x0, pos.height);
        p->fillRect(band, selectionColor);
        p->setClipRect(band, Qt::IntersectClip);
        p->setPen(selectedTextColor);
        p->drawText(base, s);
    }
    p->restore();
}

void Container::draw_list_marker(litehtml::uint_ptr hdc, const litehtml::list_marker &marker)
{
    QPainter *p = painterOf(hdc);
    if (!p)
        return;
    p->save();
    clip(p);
    p->setRenderHint(QPainter::Antialiasing);
    const QRectF r = rectOf(marker.pos);
    const QColor c = colourOf(marker.color);
    switch (marker.marker_type) {
    case litehtml::list_style_type_circle:
        p->setPen(QPen(c, 1));
        p->drawEllipse(r.adjusted(0.5, 0.5, -0.5, -0.5));
        break;
    case litehtml::list_style_type_square:
        p->fillRect(r, c);
        break;
    default:
        p->setPen(Qt::NoPen);
        p->setBrush(c);
        p->drawEllipse(r);
    }
    p->restore();
}

void Container::load_image(const char *src, const char *, bool) { images.get(src); }

void Container::get_image_size(const char *src, const char *, litehtml::size &sz)
{
    const QImage &img = images.get(src);
    sz.width = img.width();
    sz.height = img.height();
}

void Container::draw_background(litehtml::uint_ptr hdc, const std::vector<litehtml::background_paint> &bgs)
{
    QPainter *p = painterOf(hdc);
    if (!p || bgs.empty())
        return;
    p->save();
    clip(p);
    p->setRenderHint(QPainter::Antialiasing);
    p->setRenderHint(QPainter::SmoothPixmapTransform);
    // The colour is the last layer's, under every picture.
    const auto &last = bgs.back();
    if (last.color.alpha)
        p->fillPath(rounded(rectOf(last.border_box), last.border_radius).intersected([&] {
            QPainterPath c;
            c.addRect(rectOf(last.clip_box));
            return c;
        }()),
                    colourOf(last.color));
    for (auto it = bgs.rbegin(); it != bgs.rend(); ++it) {
        const QImage &img = it->image.empty() ? QImage() : images.get(it->image);
        if (img.isNull() || it->image_size.width <= 0 || it->image_size.height <= 0)
            continue;
        p->save();
        p->setClipPath(rounded(rectOf(it->border_box), it->border_radius), Qt::IntersectClip);
        p->setClipRect(rectOf(it->clip_box), Qt::IntersectClip);
        const QRectF tile(it->position_x, it->position_y, it->image_size.width, it->image_size.height);
        if (it->repeat == litehtml::background_repeat_no_repeat) {
            p->drawImage(tile, img);
        } else {
            const QImage scaled = img.scaled(tile.size().toSize(), Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
            QRectF area = rectOf(it->clip_box);
            if (it->repeat == litehtml::background_repeat_repeat_x)
                area = QRectF(area.left(), tile.top(), area.width(), tile.height());
            else if (it->repeat == litehtml::background_repeat_repeat_y)
                area = QRectF(tile.left(), area.top(), tile.width(), area.height());
            QBrush brush(scaled);
            brush.setTransform(QTransform::fromTranslate(tile.left(), tile.top()));
            p->fillRect(area, brush);
        }
        p->restore();
    }
    p->restore();
}

static Qt::PenStyle penOf(litehtml::border_style s)
{
    switch (s) {
    case litehtml::border_style_dotted:
        return Qt::DotLine;
    case litehtml::border_style_dashed:
        return Qt::DashLine;
    default:
        return Qt::SolidLine;
    }
}

static bool drawn(const litehtml::border &b)
{
    return b.width > 0 && b.style != litehtml::border_style_none && b.style != litehtml::border_style_hidden;
}

void Container::draw_borders(litehtml::uint_ptr hdc, const litehtml::borders &b, const litehtml::position &pos, bool)
{
    QPainter *p = painterOf(hdc);
    if (!p)
        return;
    p->save();
    clip(p);
    p->setRenderHint(QPainter::Antialiasing);
    const QRectF r = rectOf(pos);
    const bool same = drawn(b.top) && b.top.width == b.left.width && b.top.width == b.right.width
                      && b.top.width == b.bottom.width && b.top.color == b.left.color && b.top.color == b.right.color
                      && b.top.color == b.bottom.color && b.top.style == b.bottom.style;
    if (same) {
        // One stroke along the rounded box, half a width inside it.
        const qreal w = b.top.width;
        auto radius = b.radius;
        for (int *v : {&radius.top_left_x, &radius.top_left_y, &radius.top_right_x, &radius.top_right_y,
                       &radius.bottom_left_x, &radius.bottom_left_y, &radius.bottom_right_x, &radius.bottom_right_y})
            *v = std::max(0, *v - int(w / 2));
        QPen pen(colourOf(b.top.color), w, penOf(b.top.style));
        pen.setJoinStyle(Qt::MiterJoin);
        p->setPen(pen);
        p->setBrush(Qt::NoBrush);
        p->drawPath(rounded(r.adjusted(w / 2, w / 2, -w / 2, -w / 2), radius));
    } else {
        // Each side a band of its width (corners square).
        p->setPen(Qt::NoPen);
        if (drawn(b.top))
            p->fillRect(QRectF(r.left(), r.top(), r.width(), b.top.width), colourOf(b.top.color));
        if (drawn(b.bottom))
            p->fillRect(QRectF(r.left(), r.bottom() - b.bottom.width, r.width(), b.bottom.width),
                        colourOf(b.bottom.color));
        if (drawn(b.left))
            p->fillRect(QRectF(r.left(), r.top(), b.left.width, r.height()), colourOf(b.left.color));
        if (drawn(b.right))
            p->fillRect(QRectF(r.right() - b.right.width, r.top(), b.right.width, r.height()), colourOf(b.right.color));
    }
    p->restore();
}

void Container::on_anchor_click(const char *url, const litehtml::element::ptr &) { clicked = QString::fromUtf8(url); }

void Container::transform_text(litehtml::string &text, litehtml::text_transform tt)
{
    QString s = QString::fromUtf8(text.c_str());
    if (tt == litehtml::text_transform_uppercase)
        s = s.toUpper();
    else if (tt == litehtml::text_transform_lowercase)
        s = s.toLower();
    else if (tt == litehtml::text_transform_capitalize && !s.isEmpty())
        s[0] = s[0].toUpper();
    text = s.toStdString();
}

void Container::set_clip(const litehtml::position &pos, const litehtml::border_radiuses &r)
{
    m_clips.push_back(rounded(rectOf(pos), r));
}

void Container::del_clip()
{
    if (!m_clips.empty())
        m_clips.pop_back();
}

void Container::clip(QPainter *p) const
{
    for (const auto &c : m_clips)
        p->setClipPath(c, Qt::IntersectClip);
}

void Container::get_client_rect(litehtml::position &client) const
{
    // No viewport height: a mail's `height: 100%` (a page table, as many
    // templates have) means its content's height, not a page's.
    client = litehtml::position(0, 0, clientWidth, 0);
}

void Container::get_media_features(litehtml::media_features &m) const
{
    m.type = litehtml::media_type_screen;
    m.width = m.device_width = clientWidth;
    m.height = m.device_height = 0;
    m.color = 8;
    m.resolution = 96;
}

void Container::get_language(litehtml::string &language, litehtml::string &culture) const
{
    language = "en";
    culture = "";
}

void Container::collect(const litehtml::element::ptr &root)
{
    selection.runs.clear();
    m_runAt.clear();
    std::function<void(const litehtml::element::ptr &)> walk = [&](const litehtml::element::ptr &el) {
        if (el->css().get_display() == litehtml::display_none)
            return;
        if (el->is_text()) {
            std::string t;
            el->get_text(t);
            const litehtml::position pos = el->get_placement();
            if (t.empty() || pos.width <= 0)
                return;
            m_runAt[qint64(pos.x) << 32 | quint32(pos.y)] = int(selection.runs.size());
            selection.runs.push_back({rectOf(pos), QString::fromUtf8(t.c_str()), fontOf(el->css().get_font())});
            return;
        }
        for (const auto &c : el->children())
            walk(c);
    };
    if (root)
        walk(root);
}
