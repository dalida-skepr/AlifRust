#pragma once

// مواصفة التنسيق كما يقرأها المحلّل ويكتبها، مشتركة بين ++C ورست.
//
// كانت معرَّفة داخل FormatterUStr.cpp، ونقل المحلّل إلى رست يحتاج أن يراها
// الجسر: رست يكتب في مرآة #[repr(C)]، والجسر يقارن الإزاحات قبل أول استعمال.

enum LocaleType { // 121
	LT_NO_LOCALE = 0,
	LT_DEFAULT_LOCALE = ',',
	LT_UNDERSCORE_LOCALE = '_',
	LT_UNDER_FOUR_LOCALE,
	LT_CURRENT_LOCALE
};

class InternalFormatSpec { // 129
public:
	AlifUCS4 fillChar{};
	AlifUCS4 align{};
	AlifIntT alternate{};
	AlifIntT noNeg0{};
	AlifUCS4 sign{};
	AlifSizeT width{};
	LocaleType thousandsSeparators{};
	AlifSizeT precision{};
	AlifUCS4 type{};
};
