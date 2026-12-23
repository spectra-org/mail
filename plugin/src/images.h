// Pictures for litehtml: only data: URLs (the service inlines cid: parts
// and holds back every remote URL, M9). Anything else is refused here
// too: the plugin never touches the network or the disk.
#pragma once

#include <QImage>
#include <QString>
#include <unordered_map>
#include <string>

class Images {
public:
    // A data: URL's picture, decoded once; a null image for anything else.
    const QImage &get(const std::string &src);
    void clear() { m_cache.clear(); }
    static bool allowed(const std::string &src);

private:
    std::unordered_map<std::string, QImage> m_cache;
};
