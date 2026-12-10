# GSTool CJK

`GSToolCJK.ttf` is a static weight-400 subset of
[Noto Sans SC](https://github.com/google/fonts/tree/main/ofl/notosanssc),
distributed under the SIL Open Font License in [OFL.txt](OFL.txt).
The modified font family is named **GSTool CJK**.

The subset includes characters from the Rust sources, generated-data sources,
and JSON resources, plus Latin, Japanese kana, full-width characters, arrows,
and enclosed-number ranges. It supports the game's name tables and the UI
without depending on system fonts or a font CDN.

It was generated with fonttools 4.69.1: instantiate `wght=400`, subset the
combined character set, and rename name IDs 1, 2, 3, 4, 6, 16, and 17.
When adding UI text or supported name characters, regenerate the subset to
include the new characters. Arbitrary characters outside this subset may
display as missing glyphs.
