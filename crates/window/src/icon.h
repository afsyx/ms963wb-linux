// SPDX-License-Identifier: AGPL-3.0-only
#pragma once
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>
#include <QtGui/QPixmap>

// cxx-qt-lib'de QIcon yok; simge veriden kurulur.
inline void setWindowIcon(const QByteArray &svg)
{
    QPixmap pixmap;
    if (pixmap.loadFromData(svg, "SVG"))
        QGuiApplication::setWindowIcon(QIcon(pixmap));
}
