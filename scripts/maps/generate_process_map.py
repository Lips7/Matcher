"""Generate the Unicode transformation tables for matcher_rs."""

from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import io
import json
import sys
import unicodedata
import urllib.request
import zipfile
from pathlib import Path

import opencc
import pypinyin.pinyin_dict
from pypinyin import Style, lazy_pinyin

DELETE_CATEGORIES = frozenset(
    {
        "Cc",
        "Cf",
        "Mc",
        "Me",
        "Mn",
        "Pc",
        "Pd",
        "Pe",
        "Pf",
        "Pi",
        "Po",
        "Ps",
        "Sc",
        "Sk",
        "Sm",
        "So",
        "Zl",
        "Zp",
        "Zs",
    }
)
VARIANT_CONFIGS = ("t2s", "tw2s", "hk2s")

UNIHAN_ZIP_URL = "https://www.unicode.org/Public/17.0.0/ucd/Unihan.zip"
CONFUSABLES_URL = "https://www.unicode.org/Public/security/15.1.0/confusables.txt"
SOURCE_SHA256 = {
    UNIHAN_ZIP_URL: "f7a48b2b545acfaa77b2d607ae28747404ce02baefee16396c5d2d7a8ef34b5e",
    CONFUSABLES_URL: "8289f833e4cf78fde56b2080dc0e42934ef5182c9c3f4dd1fbdf2bced69fd5ed",
}


def download_verified(url: str) -> bytes:
    with urllib.request.urlopen(url, timeout=60) as response:
        data = response.read()
    if hashlib.sha256(data).hexdigest() != SOURCE_SHA256[url]:
        raise ValueError(f"Checksum mismatch for {url}")
    return data


KANA_BY_ROMAJI = {
    "a": "ぁあァア",
    "i": "ぃいィイ",
    "u": "ぅうゥウ",
    "e": "ぇえェエ",
    "o": "ぉおォオ",
    "ka": "かゕカヵ",
    "ga": "がガ",
    "ki": "きキ",
    "gi": "ぎギ",
    "ku": "くク",
    "gu": "ぐグ",
    "ke": "けゖケヶ",
    "ge": "げゲ",
    "ko": "こコ",
    "go": "ごゴ",
    "sa": "さサ",
    "za": "ざザ",
    "shi": "しシ",
    "ji": "じジ",
    "su": "すス",
    "zu": "ずズ",
    "se": "せセ",
    "ze": "ぜゼ",
    "so": "そソ",
    "zo": "ぞゾ",
    "ta": "たタ",
    "da": "だダ",
    "chi": "ちチ",
    "di": "ぢヂ",
    "tsu": "っつッツ",
    "du": "づヅ",
    "te": "てテ",
    "de": "でデ",
    "to": "とト",
    "do": "どド",
    "na": "なナ",
    "ni": "にニ",
    "nu": "ぬヌ",
    "ne": "ねネ",
    "no": "のノ",
    "ha": "はハ",
    "ba": "ばバ",
    "pa": "ぱパ",
    "hi": "ひヒ",
    "bi": "びビ",
    "pi": "ぴピ",
    "fu": "ふフ",
    "bu": "ぶブ",
    "pu": "ぷプ",
    "he": "へヘ",
    "be": "べベ",
    "pe": "ぺペ",
    "ho": "ほホ",
    "bo": "ぼボ",
    "po": "ぽポ",
    "ma": "まマ",
    "mi": "みミ",
    "mu": "むム",
    "me": "めメ",
    "mo": "もモ",
    "ya": "ゃやャヤ",
    "yu": "ゅゆュユ",
    "yo": "ょよョヨ",
    "ra": "らラ",
    "ri": "りリ",
    "ru": "るル",
    "re": "れレ",
    "ro": "ろロ",
    "wa": "ゎわヮワ",
    "wi": "ゐヰ",
    "we": "ゑヱ",
    "wo": "をヲ",
    "n": "んン",
    "vu": "ゔヴ",
    "va": "ヷ",
    "vi": "ヸ",
    "ve": "ヹ",
    "vo": "ヺ",
}

# Korean Revised Romanization tables

HANGUL_SYLLABLE_BASE = 0xAC00
HANGUL_SYLLABLE_END = 0xD7A3

RR_INITIAL = [
    "g",
    "kk",
    "n",
    "d",
    "tt",
    "r",
    "m",
    "b",
    "pp",
    "s",
    "ss",
    "",
    "j",
    "jj",
    "ch",
    "k",
    "t",
    "p",
    "h",
]
RR_MEDIAL = [
    "a",
    "ae",
    "ya",
    "yae",
    "eo",
    "e",
    "yeo",
    "ye",
    "o",
    "wa",
    "wae",
    "oe",
    "yo",
    "u",
    "wo",
    "we",
    "wi",
    "yu",
    "eu",
    "ui",
    "i",
]
RR_FINAL = [
    "",
    "g",
    "kk",
    "gs",
    "n",
    "nj",
    "nh",
    "d",
    "l",
    "lg",
    "lm",
    "lb",
    "ls",
    "lt",
    "lp",
    "lh",
    "m",
    "b",
    "bs",
    "s",
    "ss",
    "ng",
    "j",
    "ch",
    "k",
    "t",
    "p",
    "h",
]

# Half-width katakana → full-width katakana (1:1 codepoint mappings only)
HALFWIDTH_TO_FULLWIDTH_KATAKANA: dict[int, int] = {
    0xFF66: 0x30F2,  # ｦ → ヲ
    0xFF67: 0x30A1,  # ｧ → ァ
    0xFF68: 0x30A3,  # ｨ → ィ
    0xFF69: 0x30A5,  # ｩ → ゥ
    0xFF6A: 0x30A7,  # ｪ → ェ
    0xFF6B: 0x30A9,  # ｫ → ォ
    0xFF6C: 0x30E3,  # ｬ → ャ
    0xFF6D: 0x30E5,  # ｭ → ュ
    0xFF6E: 0x30E7,  # ｮ → ョ
    0xFF6F: 0x30C3,  # ｯ → ッ
    0xFF70: 0x30FC,  # ｰ → ー
    0xFF71: 0x30A2,  # ｱ → ア
    0xFF72: 0x30A4,  # ｲ → イ
    0xFF73: 0x30A6,  # ｳ → ウ
    0xFF74: 0x30A8,  # ｴ → エ
    0xFF75: 0x30AA,  # ｵ → オ
    0xFF76: 0x30AB,  # ｶ → カ
    0xFF77: 0x30AD,  # ｷ → キ
    0xFF78: 0x30AF,  # ｸ → ク
    0xFF79: 0x30B1,  # ｹ → ケ
    0xFF7A: 0x30B3,  # ｺ → コ
    0xFF7B: 0x30B5,  # ｻ → サ
    0xFF7C: 0x30B7,  # ｼ → シ
    0xFF7D: 0x30B9,  # ｽ → ス
    0xFF7E: 0x30BB,  # ｾ → セ
    0xFF7F: 0x30BD,  # ｿ → ソ
    0xFF80: 0x30BF,  # ﾀ → タ
    0xFF81: 0x30C1,  # ﾁ → チ
    0xFF82: 0x30C4,  # ﾂ → ツ
    0xFF83: 0x30C6,  # ﾃ → テ
    0xFF84: 0x30C8,  # ﾄ → ト
    0xFF85: 0x30CA,  # ﾅ → ナ
    0xFF86: 0x30CB,  # ﾆ → ニ
    0xFF87: 0x30CC,  # ﾇ → ヌ
    0xFF88: 0x30CD,  # ﾈ → ネ
    0xFF89: 0x30CE,  # ﾉ → ノ
    0xFF8A: 0x30CF,  # ﾊ → ハ
    0xFF8B: 0x30D2,  # ﾋ → ヒ
    0xFF8C: 0x30D5,  # ﾌ → フ
    0xFF8D: 0x30D8,  # ﾍ → ヘ
    0xFF8E: 0x30DB,  # ﾎ → ホ
    0xFF8F: 0x30DE,  # ﾏ → マ
    0xFF90: 0x30DF,  # ﾐ → ミ
    0xFF91: 0x30E0,  # ﾑ → ム
    0xFF92: 0x30E1,  # ﾒ → メ
    0xFF93: 0x30E2,  # ﾓ → モ
    0xFF94: 0x30E4,  # ﾔ → ヤ
    0xFF95: 0x30E6,  # ﾕ → ユ
    0xFF96: 0x30E8,  # ﾖ → ヨ
    0xFF97: 0x30E9,  # ﾗ → ラ
    0xFF98: 0x30EA,  # ﾘ → リ
    0xFF99: 0x30EB,  # ﾙ → ル
    0xFF9A: 0x30EC,  # ﾚ → レ
    0xFF9B: 0x30ED,  # ﾛ → ロ
    0xFF9C: 0x30EF,  # ﾜ → ワ
    0xFF9D: 0x30F3,  # ﾝ → ン
    # U+FF9E (ﾞ dakuten) and U+FF9F (ﾟ handakuten) are combining marks,
    # skipped since the page-table is 1:1 codepoint only.
}


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=(
            "Generate matcher_rs/process_map/*.txt from OpenCC, Unihan, "
            "unicodedata, and pypinyin."
        )
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[2],
        help="Repository root. Defaults to the current script's repo root.",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Verify generated output matches the checked-in files without rewriting them.",
    )
    return parser.parse_args()


def iter_scalar_chars() -> list[str]:
    return [
        chr(codepoint)
        for codepoint in range(sys.maxunicode + 1)
        if not 0xD800 <= codepoint <= 0xDFFF
    ]


def _parse_unihan_simplified_variants() -> dict[int, int]:
    """Use the first kSimplifiedVariant candidate where OpenCC has no mapping."""
    data = download_verified(UNIHAN_ZIP_URL)
    result = {}
    with (
        zipfile.ZipFile(io.BytesIO(data)) as archive,
        archive.open("Unihan_Variants.txt") as stream,
    ):
        for line in stream:
            if b"\tkSimplifiedVariant\t" not in line:
                continue
            source, _, candidates = line.split(b"\t", 2)
            cp = int(source.removeprefix(b"U+"), 16)
            target = int(candidates.split()[0].removeprefix(b"U+"), 16)
            if cp != target:
                result[cp] = target
    return result


# Unicode Confusables (UTS #39): visually similar cross-script mappings

_confusables_cache: dict[int, str] | None = None


def _download_confusables() -> dict[int, str]:
    """Download Unicode confusables table, returning {source_codepoint: target_string}.

    Only includes single-codepoint sources whose target is all ASCII Latin (a-z/A-Z).
    Used by the independent confusable transform.
    """
    global _confusables_cache
    if _confusables_cache is not None:
        return _confusables_cache

    print("Downloading confusables.txt from unicode.org...", file=sys.stderr)
    data = download_verified(CONFUSABLES_URL)

    combining_categories = frozenset({"Mn", "Mc", "Me"})
    ascii_latin = set(range(0x41, 0x5B)) | set(range(0x61, 0x7B))
    result: dict[int, str] = {}
    for line in data.decode("utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split(";")
        if len(parts) < 3:
            continue
        src_cps = [int(h, 16) for h in parts[0].strip().split()]
        tgt_cps = [int(h, 16) for h in parts[1].strip().split()]
        if len(src_cps) != 1:
            continue
        src_cp = src_cps[0]
        if src_cp < 0x80:
            continue
        # Strip combining marks from target (e.g. η → n̩ becomes n)
        raw_target = "".join(chr(cp) for cp in tgt_cps)
        stripped = "".join(
            c for c in raw_target if unicodedata.category(c) not in combining_categories
        )
        if stripped and all(ord(c) in ascii_latin for c in stripped):
            result[src_cp] = stripped

    _confusables_cache = result
    return result


def build_variant_map(chars: list[str]) -> dict[str, str]:
    # OpenCC takes precedence over Unihan and half-width mappings.
    converters = {config: opencc.OpenCC(config) for config in VARIANT_CONFIGS}
    mapping: dict[str, str] = {}
    for config in VARIANT_CONFIGS:
        converter = converters[config]
        for char in chars:
            if char in mapping:
                continue
            converted = converter.convert(char)
            if converted == char or len(converted) != 1:
                continue
            mapping[char] = converted

    for cp, target_cp in _parse_unihan_simplified_variants().items():
        char = chr(cp)
        if char not in mapping:
            target = chr(target_cp)
            if target != char:
                mapping[char] = target

    for hw_cp, fw_cp in sorted(HALFWIDTH_TO_FULLWIDTH_KATAKANA.items()):
        char = chr(hw_cp)
        if char not in mapping:
            mapping[char] = chr(fw_cp)

    # Hanja shares CJK codepoints. Converting it to Hangul would also rewrite Chinese text.

    return collapse_variants(mapping)


def collapse_variants(mapping: dict[str, str]) -> dict[str, str]:
    """Resolve chains and cycles to a single representative per component."""
    result: dict[str, str] = {}
    for start in sorted(mapping):
        path: list[str] = []
        current = start
        while current in mapping and current not in result and current not in path:
            path.append(current)
            current = mapping[current]
        if current in result:
            target = result[current]
        elif current in path:
            cycle = path[path.index(current) :]
            target = "么" if "么" in cycle else min(cycle)
        else:
            target = current
        for char in path:
            result[char] = target
    return {char: target for char, target in result.items() if char != target}


def build_delete_codepoints(chars: list[str]) -> list[int]:
    return [
        ord(char) for char in chars if unicodedata.category(char) in DELETE_CATEGORIES
    ]


def build_normalize_map(chars: list[str]) -> dict[str, str]:
    mapping = {}
    for char in chars:
        normalized = unicodedata.normalize("NFKC", char).casefold()
        if normalized != char:
            mapping[char] = normalized
    return mapping


def build_diacritic_map(chars: list[str]) -> dict[str, str]:
    mapping = {}
    for char in chars:
        if 0x0300 <= ord(char) <= 0x036F and unicodedata.category(char) == "Mn":
            mapping[char] = ""
        elif unicodedata.category(char).startswith("L") and "LATIN" in unicodedata.name(
            char, ""
        ):
            decomposed = unicodedata.normalize("NFD", char)
            stripped = "".join(c for c in decomposed if unicodedata.category(c) != "Mn")
            if stripped != char:
                mapping[char] = stripped
    return mapping


def build_confusable_map() -> dict[str, str]:
    return {
        chr(cp): target.casefold() for cp, target in _download_confusables().items()
    }


def build_digit_map(chars: list[str]) -> dict[str, str]:
    mapping: dict[str, str] = {}
    for char in chars:
        try:
            numeric = unicodedata.digit(char)
        except ValueError:
            continue
        rendered = str(numeric)
        if rendered != char:
            mapping[char] = rendered
    for digit, characters in enumerate(
        (
            "零〇",
            "一壹",
            "二贰貳",
            "三叁參",
            "四肆",
            "五伍",
            "六陆陸",
            "七柒",
            "八捌",
            "九玖",
        )
    ):
        for char in characters:
            mapping[char] = str(digit)
    return mapping


def _build_hangul_rr() -> dict[str, str]:
    """Pre-generate Revised Romanization for all 11,172 Hangul syllable blocks."""
    mapping: dict[str, str] = {}
    for cp in range(HANGUL_SYLLABLE_BASE, HANGUL_SYLLABLE_END + 1):
        idx = cp - HANGUL_SYLLABLE_BASE
        initial = idx // (21 * 28)
        medial = (idx % (21 * 28)) // 28
        final = idx % 28
        roman = RR_INITIAL[initial] + RR_MEDIAL[medial] + RR_FINAL[final]
        if roman:
            mapping[chr(cp)] = roman
    return mapping


def build_romanize_map() -> dict[str, str]:
    # Pinyin takes precedence for shared CJK ideographs.
    mapping: dict[str, str] = {}
    for codepoint in sorted(pypinyin.pinyin_dict.pinyin_dict):
        if 0xD800 <= codepoint <= 0xDFFF:
            continue
        char = chr(codepoint)
        syllables = lazy_pinyin(char, style=Style.NORMAL, strict=False)
        if len(syllables) != 1:
            continue
        syllable = syllables[0].strip().lower()
        if not syllable or syllable == char.casefold():
            continue
        mapping[char] = syllable

    for romaji, kana in KANA_BY_ROMAJI.items():
        for char in kana:
            mapping.setdefault(char, romaji)

    for char, rr in _build_hangul_rr().items():
        mapping.setdefault(char, rr)
    return mapping


CLDR_ANNOTATIONS_URL = (
    "https://raw.githubusercontent.com/unicode-org/cldr/release-48"
    "/common/annotations/en.xml"
)
SOURCE_SHA256[CLDR_ANNOTATIONS_URL] = (
    "8511aadd046fdba2f0ffe590266ced8bbf48175ad139b2675d85d7141057b235"
)

# Emoji modifier codepoints to strip (map to empty string).
EMOJI_MODIFIER_CODEPOINTS = {
    0x200D,  # Zero Width Joiner
    0xFE0F,  # Variation Selector-16
    0xFE0E,  # Variation Selector-15
    *range(0x1F3FB, 0x1F400),  # Skin tone modifiers (Fitzpatrick types 1-2 through 6)
}

# Regional indicator symbols (U+1F1E6–U+1F1FF) → lowercase letter.
REGIONAL_INDICATOR_BASE = 0x1F1E6


def _download_cldr_annotations() -> str:
    return download_verified(CLDR_ANNOTATIONS_URL).decode("utf-8")


def _parse_cldr_tts(xml_text: str) -> dict[str, str]:
    """Extract type='tts' annotations from CLDR annotationsDerived XML."""
    import xml.etree.ElementTree as ET

    root = ET.fromstring(xml_text)
    tts: dict[str, str] = {}
    for ann in root.iter("annotation"):
        if ann.get("type") != "tts":
            continue
        cp_str = ann.get("cp", "")
        text = (ann.text or "").strip()
        if len(cp_str) == 1 and text:
            tts[cp_str] = text
    return tts


def _to_snake_case(name: str) -> str:
    """Convert CLDR short name to snake_case: 'thumbs up' → 'thumbs_up'."""
    return "_".join(name.lower().split())


def build_emoji_map() -> dict[str, str]:
    xml_text = _download_cldr_annotations()
    cldr_tts = _parse_cldr_tts(xml_text)

    mapping: dict[str, str] = {}

    for char, name in cldr_tts.items():
        code = ord(char)
        cat = unicodedata.category(char)
        if cat != "So" or code < 0x200:
            continue
        snake = _to_snake_case(name)
        if snake:
            mapping[char] = snake

    for cp in sorted(EMOJI_MODIFIER_CODEPOINTS):
        char = chr(cp)
        if char not in mapping:
            mapping[char] = ""

    for offset in range(26):
        char = chr(REGIONAL_INDICATOR_BASE + offset)
        if char not in mapping:
            mapping[char] = chr(ord("a") + offset)

    return mapping


def render_mapping(mapping: dict[str, str]) -> str:
    lines = [f"{key}\t{mapping[key]}" for key in sorted(mapping)]
    return "\n".join(lines) + "\n"


def audit_idempotence(name: str, mapping: dict[str, str]) -> None:
    for source, target in mapping.items():
        repeated = "".join(mapping.get(char, char) for char in target)
        if repeated != target:
            raise ValueError(
                f"{name} is not idempotent at {source!r}: {target!r} -> {repeated!r}"
            )


def render_codepoints(codepoints: list[int]) -> str:
    return "\n".join(f"U+{codepoint:04X}" for codepoint in sorted(codepoints)) + "\n"


def collect_outputs(
    root: Path,
) -> tuple[
    dict[Path, str], dict[str, str | dict[str, str] | list[str] | dict[str, int]]
]:
    chars = iter_scalar_chars()
    process_map_dir = root / "matcher_rs" / "process_map"

    variant = build_variant_map(chars)
    delete = build_delete_codepoints(chars)
    digit = build_digit_map(chars)
    normalize = build_normalize_map(chars)
    diacritic = build_diacritic_map(chars)
    confusable = build_confusable_map()
    romanize = build_romanize_map()
    emoji = build_emoji_map()

    for name, mapping in (
        ("variant", variant),
        ("normalize", normalize),
        ("diacritic", diacritic),
        ("confusable", confusable),
        ("digit", digit),
        ("romanize", romanize),
        ("emoji", emoji),
    ):
        audit_idempotence(name, mapping)

    outputs = {
        process_map_dir / "VARIANT.txt": render_mapping(variant),
        process_map_dir / "DELETE.txt": render_codepoints(delete),
        process_map_dir / "NORMALIZE.txt": render_mapping(normalize),
        process_map_dir / "DIACRITIC.txt": render_mapping(diacritic),
        process_map_dir / "CONFUSABLE.txt": render_mapping(confusable),
        process_map_dir / "DIGIT.txt": render_mapping(digit),
        process_map_dir / "ROMANIZE.txt": render_mapping(romanize),
        process_map_dir / "EMOJI.txt": render_mapping(emoji),
    }

    manifest = {
        "python_version": ".".join(map(str, sys.version_info[:2])),
        "unicodedata_version": unicodedata.unidata_version,
        "dependencies": {
            "opencc": importlib.metadata.version("opencc"),
            "pypinyin": importlib.metadata.version("pypinyin"),
        },
        "variant_configs": list(VARIANT_CONFIGS),
        "variant_sources": [
            "opencc",
            "unihan_simplified_variant",
            "halfwidth_katakana",
        ],
        "normalize_sources": [
            "nfkc_casefold",
        ],
        "diacritic_sources": ["latin_nfd", "combining_marks_0300_036f"],
        "confusable_sources": ["unicode_confusables_ascii_latin"],
        "digit_sources": ["unicode_digit", "chinese_digit_allowlist"],
        "source_sha256": SOURCE_SHA256,
        "output_sha256": {
            path.name: hashlib.sha256(content.encode("utf8")).hexdigest()
            for path, content in outputs.items()
        },
        "romanize_sources": [
            "pypinyin",
            "kana_romaji",
            "korean_rr",
        ],
        "emoji_sources": ["cldr_annotations_en"],
        "delete_categories": sorted(DELETE_CATEGORIES),
        "counts": {
            "variant": len(variant),
            "delete": len(delete),
            "normalize": len(normalize),
            "diacritic": len(diacritic),
            "confusable": len(confusable),
            "digit": len(digit),
            "romanize": len(romanize),
            "emoji": len(emoji),
        },
    }
    outputs[process_map_dir / "manifest.json"] = (
        json.dumps(manifest, indent=2, sort_keys=True) + "\n"
    )
    return outputs, manifest


def main() -> int:
    args = parse_args()
    outputs, _manifest = collect_outputs(args.root.resolve())

    mismatches: list[Path] = []
    for path, content in outputs.items():
        current = path.read_text(encoding="utf-8") if path.exists() else None
        if current != content:
            mismatches.append(path)
            if not args.check:
                path.write_text(content, encoding="utf-8")

    if args.check:
        if mismatches:
            for path in mismatches:
                print(path.relative_to(args.root))
            return 1
        return 0

    for path in mismatches:
        print(path.relative_to(args.root))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
