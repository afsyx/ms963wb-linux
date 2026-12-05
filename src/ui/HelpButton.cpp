// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/HelpButton.hpp"
#include "core/I18n.hpp"

#include <QHBoxLayout>
#include <QIcon>
#include <QToolButton>
#include <QWhatsThis>

namespace ms963wb {

QToolButton* makeHelpButton(const QString& text, QWidget* parent) {
    auto* btn = new QToolButton(parent);
    // Breeze'de "help-contextual" bir (i) simgesidir; soru işareti "question". Tema yoksa düz "?" yazısı.
    const QIcon icon = QIcon::fromTheme(QStringLiteral("question"));
    if (icon.isNull()) {
        btn->setText(QStringLiteral("?"));
    } else {
        btn->setIcon(icon);
    }
    btn->setAutoRaise(true);
    btn->setFocusPolicy(Qt::TabFocus);
    btn->setCursor(Qt::PointingHandCursor);
    btn->setAccessibleName(TR(u"Açıklama"));
    btn->setAccessibleDescription(text);
    QObject::connect(btn, &QToolButton::clicked, btn, [btn, text]() {
        QWhatsThis::showText(btn->mapToGlobal(QPoint(0, btn->height())), text, btn);
    });
    return btn;
}

QWidget* withHelp(QWidget* field, const QString& text, QWidget* parent, bool stretchAfter) {
    auto* row = new QWidget(parent);
    auto* lay = new QHBoxLayout(row);
    lay->setContentsMargins(0, 0, 0, 0);
    lay->setSpacing(2);
    field->setParent(row);
    lay->addWidget(field, stretchAfter ? 0 : 1);
    lay->addWidget(makeHelpButton(text, row));
    if (stretchAfter) lay->addStretch(1);
    return row;
}

}  // namespace ms963wb
