// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include <QString>
#include <cstddef>

namespace ms963wb {

enum class Language { Turkish, English };

// Arayüz dili. Varsayılan Turkish (kaynak metinler Türkçedir; testler Türkçe bekler).
void setLanguage(Language lang);
Language language();

// Anahtar Türkçe kaynak metindir. Dil English ise sözlükteki İngilizce karşılığı döner;
// sözlükte yoksa (veya dil Turkish ise) Türkçe metin aynen döner.
// Not: QObject::tr ile karışmaması için ad `translate`; kısa biçim `TR(u"...")` makrosudur.
QString translate(const char16_t* turkish);

// Sözlükteki giriş sayısı (test/denetim için).
std::size_t dictionarySize();

}  // namespace ms963wb

#define TR(text) ::ms963wb::translate(text)
