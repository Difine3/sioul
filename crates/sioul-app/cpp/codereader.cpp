// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// See codereader.h. The conversions of a QImage and of a QVideoFrame to what
// ZXing-C++ reads follow its own Qt wrapper (ZXingQt.h, Apache-2.0), without
// its QObject classes: a camera frame's luminance plane is read where it is,
// with no conversion to RGB.

#include "codereader.h"

#include <QBuffer>
#include <QClipboard>
#include <QFile>
#include <QGuiApplication>
#include <QImage>
#include <QImageReader>
#include <QMimeData>
#include <QVideoFrame>

#include <exception>

// By its path in the repository: the compiler finds ZXing's own headers beside it.
#include "../../../third_party/zxing-cpp/src/ReadBarcode.h"

namespace {

// An image's long side read at most: a phone's photo (4000 × 3000) whole, a larger one scaled down.
constexpr int LONGEST = 4096;
// A file larger than this is no photo of a code: not read.
constexpr qint64 MOST_BYTES = 64 * 1024 * 1024;

QVariantList mapped(const ZXing::Barcodes &codes)
{
    QVariantList out;
    for (const auto &code : codes) {
        if (!code.isValid())
            continue;
        QVariantMap one;
        one.insert(QStringLiteral("text"), QString::fromStdString(code.text(ZXing::TextMode::HRI)));
        one.insert(QStringLiteral("format"), QString::fromStdString(ZXing::ToString(code.format())));
        one.insert(QStringLiteral("gs1"), code.contentType() == ZXing::ContentType::GS1);
        out.append(one);
    }
    return out;
}

// One image, no hurry: every effort.
ZXing::ReaderOptions imageOptions()
{
    ZXing::ReaderOptions options;
    options.setTryHarder(true).setTryRotate(true).setTryInvert(true).setTryDownscale(true).setTextMode(ZXing::TextMode::HRI);
    return options;
}

// A camera's frames, many a second: the quick way, a frame missed is the next one's.
ZXing::ReaderOptions frameOptions()
{
    ZXing::ReaderOptions options;
    options.setTryHarder(false).setTryRotate(true).setTryInvert(false).setTryDownscale(true).setTextMode(ZXing::TextMode::HRI).setMaxNumberOfSymbols(4);
    return options;
}

QVariantList readQImage(const QImage &given, const ZXing::ReaderOptions &options)
{
    if (given.isNull())
        return {};
    ZXing::ImageFormat format = ZXing::ImageFormat::None;
    switch (given.format()) {
    case QImage::Format_ARGB32:
    case QImage::Format_RGB32:
#if Q_BYTE_ORDER == Q_LITTLE_ENDIAN
        format = ZXing::ImageFormat::BGRA;
#else
        format = ZXing::ImageFormat::ARGB;
#endif
        break;
    case QImage::Format_RGB888: format = ZXing::ImageFormat::RGB; break;
    case QImage::Format_RGBX8888:
    case QImage::Format_RGBA8888: format = ZXing::ImageFormat::RGBA; break;
    case QImage::Format_Grayscale8: format = ZXing::ImageFormat::Lum; break;
    default: break;
    }
    const QImage image = format == ZXing::ImageFormat::None ? given.convertToFormat(QImage::Format_Grayscale8) : given;
    if (format == ZXing::ImageFormat::None)
        format = ZXing::ImageFormat::Lum;
    // ZXing says what it cannot read by an exception (an image it refuses): no code, never the window's end.
    try {
        return mapped(ZXing::ReadBarcodes({image.constBits(), image.width(), image.height(), format, static_cast<int>(image.bytesPerLine())}, options));
    } catch (const std::exception &) {
        return {};
    }
}

QVariantList readFrame(const QVideoFrame &given)
{
    ZXing::ImageFormat format = ZXing::ImageFormat::None;
    int pixStride = 0;
    int pixOffset = 0;
    switch (given.pixelFormat()) {
    case QVideoFrameFormat::Format_ARGB8888:
    case QVideoFrameFormat::Format_ARGB8888_Premultiplied:
    case QVideoFrameFormat::Format_XRGB8888: format = ZXing::ImageFormat::ARGB; break;
    case QVideoFrameFormat::Format_BGRA8888:
    case QVideoFrameFormat::Format_BGRA8888_Premultiplied:
    case QVideoFrameFormat::Format_BGRX8888: format = ZXing::ImageFormat::BGRA; break;
    case QVideoFrameFormat::Format_ABGR8888:
    case QVideoFrameFormat::Format_XBGR8888: format = ZXing::ImageFormat::ABGR; break;
    case QVideoFrameFormat::Format_RGBA8888:
    case QVideoFrameFormat::Format_RGBX8888: format = ZXing::ImageFormat::RGBA; break;
    case QVideoFrameFormat::Format_P010:
    case QVideoFrameFormat::Format_P016: format = ZXing::ImageFormat::Lum, pixStride = 1; break;
    case QVideoFrameFormat::Format_YUV420P:
    case QVideoFrameFormat::Format_YUV422P:
    case QVideoFrameFormat::Format_NV12:
    case QVideoFrameFormat::Format_NV21:
    case QVideoFrameFormat::Format_IMC1:
    case QVideoFrameFormat::Format_IMC2:
    case QVideoFrameFormat::Format_IMC3:
    case QVideoFrameFormat::Format_IMC4:
    case QVideoFrameFormat::Format_YV12:
    case QVideoFrameFormat::Format_Y8: format = ZXing::ImageFormat::Lum; break;
    case QVideoFrameFormat::Format_AYUV_Premultiplied:
    case QVideoFrameFormat::Format_AYUV: format = ZXing::ImageFormat::Lum, pixStride = 4, pixOffset = 1; break;
    case QVideoFrameFormat::Format_UYVY: format = ZXing::ImageFormat::Lum, pixStride = 2, pixOffset = 1; break;
    case QVideoFrameFormat::Format_YUYV: format = ZXing::ImageFormat::Lum, pixStride = 2; break;
    case QVideoFrameFormat::Format_Y16: format = ZXing::ImageFormat::Lum, pixStride = 2, pixOffset = 1; break;
    default: break;
    }
    if (format == ZXing::ImageFormat::None)
        return readQImage(given.toImage(), frameOptions());
    QVideoFrame frame = given;
    if (!frame.isValid() || !frame.map(QVideoFrame::ReadOnly))
        return {};
    QVariantList codes;
    if (frame.bits(0) != nullptr) {
        try {
            codes = mapped(ZXing::ReadBarcodes({frame.bits(0) + pixOffset, frame.width(), frame.height(), format, frame.bytesPerLine(0), pixStride}, frameOptions()));
        } catch (const std::exception &) {
        }
    }
    frame.unmap();
    return codes;
}

} // namespace

CodeReader::CodeReader(QObject *parent)
    : QObject(parent)
{
    // One frame at a time: a phone's cores stay free for the window.
    m_pool.setMaxThreadCount(1);
}

CodeReader::~CodeReader()
{
    m_active = false;
    if (m_sink)
        disconnect(m_sink, nullptr, this, nullptr);
    m_pool.waitForDone();
}

QObject *CodeReader::videoSink() const
{
    return m_sink;
}

void CodeReader::setVideoSink(QObject *given)
{
    QVideoSink *sink = qobject_cast<QVideoSink *>(given);
    if (m_sink == sink)
        return;
    if (m_sink)
        disconnect(m_sink, nullptr, this, nullptr);
    m_sink = sink;
    if (m_sink)
        connect(m_sink, &QVideoSink::videoFrameChanged, this, &CodeReader::frame);
    Q_EMIT videoSinkChanged();
}

bool CodeReader::active() const
{
    return m_active;
}

void CodeReader::setActive(bool active)
{
    if (m_active == active)
        return;
    m_active = active;
    Q_EMIT activeChanged();
}

void CodeReader::frame(const QVideoFrame &frame)
{
    if (!m_active || !frame.isValid())
        return;
    bool idle = false;
    if (!m_busy.compare_exchange_strong(idle, true))
        return;
    QPointer<CodeReader> self(this);
    m_pool.start([self, frame, this]() {
        const QVariantList codes = readFrame(frame);
        m_busy = false;
        if (!codes.isEmpty() && self)
            QMetaObject::invokeMethod(self, [self, codes]() {
                if (self && self->m_active)
                    Q_EMIT self->found(codes);
            }, Qt::QueuedConnection);
    });
}

bool CodeReader::reading() const
{
    return m_reading > 0;
}

void CodeReader::readImage(const QUrl &file)
{
    // The file's bytes read here (a phone's content:// address is Android's, on the window's thread),
    // decoded and read on the reader's thread.
    const QString path = file.isLocalFile() ? file.toLocalFile() : file.toString();
    QFile opened(path);
    QByteArray bytes;
    if (opened.open(QIODevice::ReadOnly) && opened.size() <= MOST_BYTES)
        bytes = opened.read(MOST_BYTES);
    readLater(bytes, QImage());
}

void CodeReader::readClipboard()
{
    const QClipboard *clipboard = QGuiApplication::clipboard();
    const QMimeData *data = clipboard != nullptr ? clipboard->mimeData() : nullptr;
    if (data != nullptr && data->hasImage()) {
        readLater(QByteArray(), qvariant_cast<QImage>(data->imageData()));
        return;
    }
    // A file copied in a file manager: its address.
    if (data != nullptr && data->hasUrls() && !data->urls().isEmpty()) {
        readImage(data->urls().first());
        return;
    }
    readLater(QByteArray(), QImage());
}

void CodeReader::readLater(const QByteArray &bytes, const QImage &image)
{
    ++m_reading;
    if (m_reading == 1)
        Q_EMIT readingChanged();
    QPointer<CodeReader> self(this);
    m_pool.start([self, bytes, image]() {
        QImage read = image;
        if (!bytes.isEmpty()) {
            QBuffer buffer;
            buffer.setData(bytes);
            buffer.open(QIODevice::ReadOnly);
            QImageReader reader(&buffer);
            reader.setAutoTransform(true);
            const QSize size = reader.size();
            if (size.isValid() && qMax(size.width(), size.height()) > LONGEST)
                reader.setScaledSize(size.scaled(LONGEST, LONGEST, Qt::KeepAspectRatio));
            read = reader.read();
        } else if (!read.isNull() && qMax(read.width(), read.height()) > LONGEST) {
            read = read.scaled(LONGEST, LONGEST, Qt::KeepAspectRatio, Qt::SmoothTransformation);
        }
        const QVariantList codes = readQImage(read, imageOptions());
        QMetaObject::invokeMethod(self, [self, codes]() {
            if (!self)
                return;
            --self->m_reading;
            if (self->m_reading == 0)
                Q_EMIT self->readingChanged();
            Q_EMIT self->imageRead(codes);
        }, Qt::QueuedConnection);
    });
}

bool CodeReader::clipboardHasImage() const
{
    const QClipboard *clipboard = QGuiApplication::clipboard();
    const QMimeData *data = clipboard != nullptr ? clipboard->mimeData() : nullptr;
    return data != nullptr && (data->hasImage() || (data->hasUrls() && !data->urls().isEmpty()));
}
