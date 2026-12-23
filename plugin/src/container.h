// litehtml's document_container on QPainter: fonts, text, backgrounds,
// borders (with their radii), pictures and list markers. It never loads
// anything: no CSS imports, only data: pictures (Images). The
// text runs (Selection) come from the laid-out tree (`collect`).
#pragma once

#include "images.h"
#include "selection.h"

#include <QColor>
#include <QPainterPath>
#include <QString>
#include <litehtml.h>
#include <unordered_map>
#include <vector>

class QPainter;

class Container : public litehtml::document_container {
public:
    QString family = QStringLiteral("sans-serif");
    int fontSize = 14;
    int clientWidth = 600;
    Images images;
    Selection selection;
    QColor selectionColor{0x8a, 0xad, 0xf4};
    QColor selectedTextColor{0x24, 0x27, 0x3a};
    // What a click and the pointer last asked for.
    QString clicked;
    QString cursor;

    litehtml::uint_ptr create_font(const char *faceName, int size, int weight, litehtml::font_style italic,
                                   unsigned int decoration, litehtml::font_metrics *fm) override;
    void delete_font(litehtml::uint_ptr hFont) override;
    int text_width(const char *text, litehtml::uint_ptr hFont) override;
    void draw_text(litehtml::uint_ptr hdc, const char *text, litehtml::uint_ptr hFont, litehtml::web_color color,
                   const litehtml::position &pos) override;
    int pt_to_px(int pt) const override { return pt * 96 / 72; }
    int get_default_font_size() const override { return fontSize; }
    const char *get_default_font_name() const override;
    void draw_list_marker(litehtml::uint_ptr hdc, const litehtml::list_marker &marker) override;
    void load_image(const char *src, const char *baseurl, bool redraw_on_ready) override;
    void get_image_size(const char *src, const char *baseurl, litehtml::size &sz) override;
    void draw_background(litehtml::uint_ptr hdc, const std::vector<litehtml::background_paint> &bg) override;
    void draw_borders(litehtml::uint_ptr hdc, const litehtml::borders &borders, const litehtml::position &draw_pos,
                      bool root) override;
    void set_caption(const char *) override {}
    void set_base_url(const char *) override {}
    void link(const std::shared_ptr<litehtml::document> &, const litehtml::element::ptr &) override {}
    void on_anchor_click(const char *url, const litehtml::element::ptr &el) override;
    void set_cursor(const char *c) override { cursor = QString::fromUtf8(c); }
    void transform_text(litehtml::string &text, litehtml::text_transform tt) override;
    // No CSS from anywhere but the mail itself.
    void import_css(litehtml::string &text, const litehtml::string &, litehtml::string &) override { text.clear(); }
    void set_clip(const litehtml::position &pos, const litehtml::border_radiuses &bdr_radius) override;
    void del_clip() override;
    void get_client_rect(litehtml::position &client) const override;
    litehtml::element::ptr create_element(const char *, const litehtml::string_map &,
                                          const std::shared_ptr<litehtml::document> &) override
    {
        return nullptr;
    }
    void get_media_features(litehtml::media_features &media) const override;
    void get_language(litehtml::string &language, litehtml::string &culture) const override;

    // The laid-out words and spaces in document order, for selecting.
    void collect(const litehtml::element::ptr &root);

private:
    std::string m_familyUtf8;
    std::vector<QPainterPath> m_clips;
    // A run by where it is drawn (x, y): its selected part when painting.
    std::unordered_map<qint64, int> m_runAt;
    void clip(QPainter *p) const;
};
