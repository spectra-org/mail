#include "images.h"

#include <QByteArray>
#include <QUrl>

bool Images::allowed(const std::string &src)
{
    return src.rfind("data:image/", 0) == 0;
}

static QImage decode(const std::string &src)
{
    const auto comma = src.find(',');
    if (!Images::allowed(src) || comma == std::string::npos)
        return {};
    const std::string head = src.substr(0, comma);
    const QByteArray data = QByteArray::fromRawData(src.data() + comma + 1, src.size() - comma - 1);
    const QByteArray bytes = head.find(";base64") != std::string::npos
                                 ? QByteArray::fromBase64(data)
                                 : QByteArray::fromPercentEncoding(data);
    // Huge pictures cost memory, not detail: a mail's are a few hundred px.
    QImage img = QImage::fromData(bytes);
    if (img.width() > 4096 || img.height() > 8192)
        img = img.scaled(4096, 8192, Qt::KeepAspectRatio, Qt::SmoothTransformation);
    return img;
}

const QImage &Images::get(const std::string &src)
{
    auto it = m_cache.find(src);
    if (it == m_cache.end())
        it = m_cache.emplace(src, decode(src)).first;
    return it->second;
}
