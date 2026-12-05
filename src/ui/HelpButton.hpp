// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include <QString>

#include <QToolButton>
class QWidget;

namespace ms963wb {

// Açıklama metni için küçük (?) düğmesi: tıklayınca metni balonda gösterir. Hover'da bir şey çıkmaz,
// böylece uzun açıklamalar ekranda yer kaplamaz ve fare gezdirirken araya girmez.
QToolButton* makeHelpButton(const QString& text, QWidget* parent);

// `field` ve yanına (?) düğmesi: form satırlarında ve onay kutularında kullanılır.
// `stretchAfter`: true ise (onay kutusu gibi) düğmeden sonra boşluk bırakılır; false ise `field` genişler.
QWidget* withHelp(QWidget* field, const QString& text, QWidget* parent, bool stretchAfter = false);

}  // namespace ms963wb
