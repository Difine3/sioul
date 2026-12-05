// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// Barcodes and QR codes read for supplies (docs/supplies.md, "Codes"), by
// ZXing-C++ (third_party/zxing-cpp, its readers alone): from an image opened,
// dropped or pasted, once; and from the camera's frames while `active`, on a
// thread of its own, a frame dropped while the last one is still being read.
// Each code found is a map: its text in GS1's human form ("(01)…(17)…" for a
// GS1 code), its format's name ("EAN-13", "QR Code") and whether it holds GS1
// data. What the text fills is Rust's (sioul_core::barcodes).

#pragma once

#include <QObject>
#include <QPointer>
#include <QThreadPool>
#include <QUrl>
#include <QVariantList>
#include <QVideoSink>
#include <QtQml/qqmlregistration.h>

#include <atomic>

class CodeReader : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    // A QVideoSink (VideoOutput.videoSink), typed QObject so that the module's types need not know Qt Multimedia's.
    Q_PROPERTY(QObject *videoSink READ videoSink WRITE setVideoSink NOTIFY videoSinkChanged)
    Q_PROPERTY(bool active READ active WRITE setActive NOTIFY activeChanged)

public:
    explicit CodeReader(QObject *parent = nullptr);
    ~CodeReader() override;

    QObject *videoSink() const;
    void setVideoSink(QObject *sink);
    bool active() const;
    void setActive(bool active);

    // The codes of an image file (a local file, or a phone's content:// address).
    Q_INVOKABLE QVariantList readImage(const QUrl &file) const;
    // The codes of the image on the clipboard; none when it holds no image.
    Q_INVOKABLE QVariantList readClipboard() const;
    // Whether the clipboard holds an image, for "Paste an image".
    Q_INVOKABLE bool clipboardHasImage() const;

Q_SIGNALS:
    void videoSinkChanged();
    void activeChanged();
    // The codes of a camera frame, when it held any.
    void found(const QVariantList &codes);

private:
    void frame(const QVideoFrame &frame);

    QPointer<QVideoSink> m_sink;
    bool m_active = false;
    std::atomic<bool> m_busy{false};
    QThreadPool m_pool;
};
