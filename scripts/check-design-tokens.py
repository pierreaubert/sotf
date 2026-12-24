#!/usr/bin/env python3
"""Design-token drift guard for app-gpui.

Eight checks run together:

1. Hardcoded pixel sizes — fails when a raw numeric `px(...)` /
   `gpui::px(...)` call appears in GPUI component or UI code outside
   the design-token source-of-truth files. Migrate to a `Ds` token
   (`d.pad_x`, `d.grid`, ...) or mark `// intentional: <reason>`.

2. Manual `Text::new(..)` builder chains that have a semantic constructor.
   E.g. `Text::new(x).size(Xs).muted(true)` should be `Text::caption(x)`,
   `Text::new(x).size(Md).weight(Semibold)` (or `.weight(...).size(...)`)
   should be `Text::section_header(x)`. The full role → constructor map lives
   in `crates/app-gpui/CLAUDE.md` ('Typography conventions').

3. Hardcoded UI colors and raw rem spacing in app UI code. Colors belong in
   `Theme` / `ThemeFeedback` / `ThemePluginPalette` and should be consumed via
   `theme.*` or helpers such as `Theme::with_opacity(...)`; spacing belongs in
   `Ds`.

4. `Button::...build(` / `IconButton::...build_with_theme(` bypasses — buttons
   must render via `RenderOnce` so `DesignSystem` control heights, focus, and
   accessibility registration apply consistently.

5. `IconButtonSize::Custom(...)` — use standard `IconButtonSize::{Xs,Sm,Md,Lg,Xl}`
   tiers driven by `DesignSystem::control_heights`.

6. Icon-in-button pairing — `Icon::new(...)` inside `IconButton::with_child(...)`
   or `Button::custom_icon_left/right(...)` must carry an explicit size (or use
   `Icon::for_icon_button` / `Icon::for_button`) and stay within the `[0.45, 0.72]`
   icon-to-button fill ratio.

7. Tailwind spacing and typography helper bypasses (`.gap_1()`, `.p_2()`,
   `.py_1p5()`, `.text_sm()`, etc.) outside `Ds`.

All checks share the same exception system: an `// intentional: <reason>`
comment on the same line or within 8 lines above (not crossing a blank
line) opts out. A file-level `// intentional-file: <reason>` marker
exempts the whole file (used for chart/meter code with intrinsically
pixel-driven layout).

Usage:
    scripts/check-design-tokens.py
    scripts/check-design-tokens.py --help

Exit codes:
    0  no violations
    1  one or more violations
    2  usage error
"""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path

SEARCH_PATHS: tuple[Path, ...] = (
    Path("crates/app-gpui/components"),
    Path("crates/app-gpui/ui"),
)

# Files exempt from the check. Each is a source-of-truth for design tokens
# or is system plumbing that must work in absolute pixels.
ALLOWLIST: frozenset[Path] = frozenset(
    {
        Path("crates/app-gpui/components/design.rs"),
        Path("crates/app-gpui/components/icons/mod.rs"),
        Path("crates/app-gpui/ui/render.rs"),
    }
)

# Theme source-of-truth files may define colors directly. App chrome should not.
THEME_SOURCE_PATH_FRAGMENTS: tuple[str, ...] = (
    "/app/theme/",
    "/components/plugins/theme/",
)

# Path fragments that exempt a file entirely (tests use raw pixels freely).
EXEMPT_PATH_FRAGMENTS: tuple[str, ...] = ("/tests/",)
EXEMPT_FILE_NAMES: frozenset[str] = frozenset({"tests.rs"})

# Numeric px calls are design-token drift whether positive, negative, integer,
# or fractional. Dynamic `px(width)` / `px(CHART_W)` calls are usually
# layout/math driven, so this guard only catches literal numbers.
PX_RE = re.compile(
    r"(?<![A-Za-z0-9_])(?:gpui::)?px\(\s*[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[fF](?:32|64))?\s*\)"
)
RAW_SPACING_RE = re.compile(
    r"\.(?:gap|p|px|py|pt|pr|pb|pl|m|mx|my|mt|mr|mb|ml)\(\s*rems\(\s*[+-]?(?:\d+(?:\.\d*)?|\.\d+)"
)
RAW_COLOR_RE = re.compile(
    r"(?:\bgpui::)?(?:rgba?|hsla?)\(\s*(?:0x[0-9A-Fa-f]{6,8}|#[0-9A-Fa-f]{3,8})"
    r"|\bgpui::(?:white|black)\(\)"
    r"|\b(?:white|black)\(\)"
)
COLOR_STRUCT_START_RE = re.compile(r"\b(?:gpui::)?(?:Rgba|Hsla)\s*\{")
COLOR_LITERAL_FIELD_RE = re.compile(
    r"\b(?:r|g|b|a|h|s|l):\s*[+-]?(?:\d+(?:\.\d*)?|\.\d+)"
)
INTENTIONAL_RE = re.compile(r"//.*\bintentional\b", re.IGNORECASE)
FILE_OPT_OUT_RE = re.compile(r"//\s*intentional-file\b", re.IGNORECASE)
LOOKBACK_LINES = 8
# Permit harmless builder methods between typography markers, but do not cross
# into sibling GPUI children; that would conflate separate text elements.
TEXT_CHAIN_GAP = r"(?:(?!;|\n\s*\.child(?:ren)?\().){0,240}?"

BUTTON_BUILD_RE = re.compile(
    r"(?:\b(?:gpui_ui_kit::)?(?:Button|IconButton)::(?:new|with_child)\("
    r"(?:(?!;|\n\s*\.(?:child(?:ren)?|header|footer|content)\().){0,900}?"
    r"\.build(?:_with_theme(?:_and_design)?)?\("
    r"|\bbutton\.build(?:_with_theme(?:_and_design)?)?\()",
    re.DOTALL,
)
ICON_BUTTON_CUSTOM_RE = re.compile(r"\b(?:gpui_ui_kit::)?IconButtonSize::Custom\s*\(")
TAILWIND_BYPASS_RE = re.compile(
    r"\.(?:gap_[0-9]+|p_[0-9]+|px_[0-9]+|py_[0-9p]+|pt_[0-9]+|pr_[0-9]+|pb_[0-9]+|pl_[0-9]+"
    r"|m_[0-9]+|mx_[0-9]+|my_[0-9]+|mt_[0-9]+|mr_[0-9]+|mb_[0-9]+|ml_[0-9]+"
    r"|text_(?:xs|sm|base|lg|xl|2xl|3xl))\(\s*\)"
)
ICON_NEW_RE = re.compile(r"\bIcon::new\(")
ICON_EXPLICIT_SIZE_RE = re.compile(
    r"\.(?:(xs|small|md|lg|xl)\(\s*\)|size\(\s*(?:IconSize::(Xs|Sm|Md|Lg|Xl|Xxl)|[A-Za-z_][A-Za-z0-9_:()]*)\s*\))"
)
ICON_BUTTON_SIZE_RE = re.compile(r"\.size\(\s*(?:gpui_ui_kit::)?IconButtonSize::(Xs|Sm|Md|Lg|Xl)\s*\)")

ICON_PX_BY_TIER: dict[str, float] = {
    "xs": 12.0,
    "Xs": 12.0,
    "small": 16.0,
    "Sm": 16.0,
    "md": 20.0,
    "Md": 20.0,
    "lg": 24.0,
    "Lg": 24.0,
    "xl": 32.0,
    "Xl": 32.0,
    "Xxl": 36.0,
}
ICON_BUTTON_PX_BY_TIER: dict[str, float] = {
    "Xs": 24.0,
    "Sm": 28.0,
    "Md": 34.0,
    "Lg": 40.0,
    "Xl": 48.0,
}
ICON_RATIO_MIN = 0.45
ICON_RATIO_MAX = 0.72

# Pairs of (regex, suggested_constructor, justification_hint).
# Each regex matches a manual builder chain (in either attribute order) that
# has a semantic-Text constructor in `gpui_ui_kit::Text` / `Heading`. Matched
# chains are behavior-equivalent to the constructor — migrate the call site or
# mark the line `// intentional: <reason>` to opt out.
#
# Dynamic patterns like `weight(if cond { Semibold } else { Normal })` do
# NOT match these regexes because the literal `(TextWeight::X)` shape is
# required.
TEXT_BUILDER_PATTERNS: tuple[tuple[re.Pattern[str], str, str], ...] = (
    (
        re.compile(
            r"\.size\(TextSize::Xs\)" + TEXT_CHAIN_GAP + r"\.muted\(true\)"
            r"|\.muted\(true\)" + TEXT_CHAIN_GAP + r"\.size\(TextSize::Xs\)",
            re.DOTALL,
        ),
        "Text::caption",
        "Xs + muted(true)",
    ),
    (
        re.compile(
            r"\.size\(TextSize::Xs\)" + TEXT_CHAIN_GAP + r"\.color\(theme\.text_muted\)"
            r"|\.color\(theme\.text_muted\)" + TEXT_CHAIN_GAP + r"\.size\(TextSize::Xs\)",
            re.DOTALL,
        ),
        "Text::caption",
        "Xs + theme.text_muted",
    ),
    (
        re.compile(
            r"\.size\(TextSize::Xs\)" + TEXT_CHAIN_GAP + r"\.weight\(TextWeight::Bold\)"
            r"|\.weight\(TextWeight::Bold\)" + TEXT_CHAIN_GAP + r"\.size\(TextSize::Xs\)",
            re.DOTALL,
        ),
        "Text::eyebrow",
        "Xs + Bold",
    ),
    (
        re.compile(
            r"\.size\(TextSize::(?:Md|Sm)\)"
            + TEXT_CHAIN_GAP
            + r"\.weight\(TextWeight::Semibold\)"
            r"|\.weight\(TextWeight::Semibold\)"
            + TEXT_CHAIN_GAP
            + r"\.size\(TextSize::(?:Md|Sm)\)",
            re.DOTALL,
        ),
        "Text::section_header",
        "Md/Sm + Semibold",
    ),
    (
        re.compile(
            r"\.size\(TextSize::Sm\)" + TEXT_CHAIN_GAP + r"\.weight\(TextWeight::Medium\)"
            r"|\.weight\(TextWeight::Medium\)" + TEXT_CHAIN_GAP + r"\.size\(TextSize::Sm\)",
            re.DOTALL,
        ),
        "Text::label",
        "Sm + Medium",
    ),
    (
        re.compile(
            r"\.size\(TextSize::Md\)" + TEXT_CHAIN_GAP + r"\.weight\(TextWeight::Bold\)"
            r"|\.weight\(TextWeight::Bold\)" + TEXT_CHAIN_GAP + r"\.size\(TextSize::Md\)",
            re.DOTALL,
        ),
        "Heading::h4",
        "Md + Bold",
    ),
)


def is_exempt(relative_path: Path) -> bool:
    if relative_path in ALLOWLIST:
        return True
    if relative_path.name in EXEMPT_FILE_NAMES:
        return True
    path_str = relative_path.as_posix()
    return any(fragment in f"/{path_str}" for fragment in EXEMPT_PATH_FRAGMENTS)


def is_theme_source(relative_path: Path) -> bool:
    path_str = relative_path.as_posix()
    return any(fragment in f"/{path_str}" for fragment in THEME_SOURCE_PATH_FRAGMENTS)


def _is_justified(lines: list[str], idx: int) -> bool:
    """True iff the given line is exempted by an `// intentional:` marker on
    the same line or within LOOKBACK_LINES above (stopping at the first
    blank line)."""
    if INTENTIONAL_RE.search(lines[idx]):
        return True
    start = max(0, idx - LOOKBACK_LINES)
    for prev_idx in range(idx - 1, start - 1, -1):
        prev = lines[prev_idx].rstrip()
        if prev == "":
            return False
        if INTENTIONAL_RE.search(prev):
            return True
    return False


def check_file(path: Path) -> list[tuple[int, str]]:
    """Return a list of (line_number, line_content) for unjustified numeric `px(...)` sites."""
    violations: list[tuple[int, str]] = []
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return violations

    # File-level opt-out: any `// intentional-file: <reason>` marker in the
    # file exempts the whole file. Used for chart/meter/table code whose
    # pixel dimensions are intrinsically layout-driven.
    if FILE_OPT_OUT_RE.search(text):
        return violations

    lines = text.splitlines()

    for idx, line in enumerate(lines):
        stripped = line.lstrip()
        # Skip lines that are themselves comments — `// assert_eq!(... px(12.0))`
        # in commented-out code shouldn't fail the check.
        if stripped.startswith("//"):
            continue
        if not PX_RE.search(line):
            continue
        if _is_justified(lines, idx):
            continue
        violations.append((idx + 1, line.rstrip()))
    return violations


def check_spacing(path: Path) -> list[tuple[int, str]]:
    """Return unjustified raw `rems(...)` calls used as gap/padding/margin."""
    violations: list[tuple[int, str]] = []
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return violations

    if FILE_OPT_OUT_RE.search(text):
        return violations

    lines = text.splitlines()
    for idx, line in enumerate(lines):
        stripped = line.lstrip()
        if stripped.startswith("//"):
            continue
        if not RAW_SPACING_RE.search(line):
            continue
        if _is_justified(lines, idx):
            continue
        violations.append((idx + 1, line.rstrip()))
    return violations


def check_color(path: Path, relative_path: Path) -> list[tuple[int, str]]:
    """Return unjustified raw UI color constructors/literals outside theme sources."""
    violations: list[tuple[int, str]] = []
    if is_theme_source(relative_path):
        return violations
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return violations

    if FILE_OPT_OUT_RE.search(text):
        return violations

    lines = text.splitlines()
    for idx, line in enumerate(lines):
        stripped = line.lstrip()
        if stripped.startswith("//"):
            continue
        has_raw_call = RAW_COLOR_RE.search(line) is not None
        has_raw_struct = False
        is_color_return_signature = re.search(r"\bfn\b", stripped) and (
            "Rgba" in stripped or "Hsla" in stripped
        )
        if not is_color_return_signature and COLOR_STRUCT_START_RE.search(line):
            block = "\n".join(lines[idx : min(len(lines), idx + 8)])
            has_raw_struct = COLOR_LITERAL_FIELD_RE.search(block) is not None
        if not has_raw_call and not has_raw_struct:
            continue
        if _is_justified(lines, idx):
            continue
        violations.append((idx + 1, line.rstrip()))
    return violations


def check_text_builder(path: Path) -> list[tuple[int, str, str]]:
    """Return a list of (line_number, suggested_constructor, justification_hint)
    for manual `Text::new(..)` builder chains that have a semantic constructor.

    Matches builder chains across line boundaries (whitespace in regexes
    spans newlines), so e.g. a chain split across `.size(...)\n.weight(...)`
    is detected. The first matching line is reported.
    """
    violations: list[tuple[int, str, str]] = []
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return violations

    if FILE_OPT_OUT_RE.search(text):
        return violations

    lines = text.splitlines()
    seen: set[tuple[int, str]] = set()
    for pattern, constructor, hint in TEXT_BUILDER_PATTERNS:
        for match in pattern.finditer(text):
            line_idx = text.count("\n", 0, match.start())
            if (line_idx, constructor) in seen:
                continue
            # Skip if the line is itself a comment (e.g. doc example).
            if lines[line_idx].lstrip().startswith("//"):
                continue
            if _is_justified(lines, line_idx):
                continue
            seen.add((line_idx, constructor))
            violations.append((line_idx + 1, constructor, hint))
    violations.sort(key=lambda v: v[0])
    return violations


def check_button_build(path: Path) -> list[tuple[int, str]]:
    """Return unjustified `Button::...build(` / `IconButton::...build_with_theme(` calls."""
    violations: list[tuple[int, str]] = []
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return violations

    if FILE_OPT_OUT_RE.search(text):
        return violations

    lines = text.splitlines()
    seen: set[int] = set()
    for match in BUTTON_BUILD_RE.finditer(text):
        build_pos = match.group(0).rfind(".build")
        line_idx = text.count("\n", 0, match.start() + max(build_pos, 0))
        if line_idx in seen:
            continue
        if lines[line_idx].lstrip().startswith("//"):
            continue
        if _is_justified(lines, line_idx):
            continue
        seen.add(line_idx)
        violations.append((line_idx + 1, lines[line_idx].rstrip()))
    violations.sort(key=lambda v: v[0])
    return violations


def check_icon_button_custom(path: Path) -> list[tuple[int, str]]:
    """Return unjustified `IconButtonSize::Custom(...)` calls."""
    violations: list[tuple[int, str]] = []
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return violations

    if FILE_OPT_OUT_RE.search(text):
        return violations

    lines = text.splitlines()
    for idx, line in enumerate(lines):
        if line.lstrip().startswith("//"):
            continue
        if not ICON_BUTTON_CUSTOM_RE.search(line):
            continue
        if _is_justified(lines, idx):
            continue
        violations.append((idx + 1, line.rstrip()))
    return violations


def check_tailwind_bypass(path: Path) -> list[tuple[int, str]]:
    """Return unjustified Tailwind spacing/text utility calls bypassing `Ds`."""
    violations: list[tuple[int, str]] = []
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return violations

    if FILE_OPT_OUT_RE.search(text):
        return violations

    lines = text.splitlines()
    for idx, line in enumerate(lines):
        if line.lstrip().startswith("//"):
            continue
        if not TAILWIND_BYPASS_RE.search(line):
            continue
        if _is_justified(lines, idx):
            continue
        violations.append((idx + 1, line.rstrip()))
    return violations


def _balanced_call_end(text: str, open_paren_idx: int) -> int:
    """Return index immediately after the matching `)` for `text[open_paren_idx]`."""
    depth = 0
    in_str = False
    escape = False
    for idx in range(open_paren_idx, len(text)):
        ch = text[idx]
        if in_str:
            if escape:
                escape = False
            elif ch == "\\":
                escape = True
            elif ch == '"':
                in_str = False
            continue
        if ch == '"':
            in_str = True
        elif ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if depth == 0:
                return idx + 1
    return len(text)


def check_icon_pairing(path: Path) -> list[tuple[int, str]]:
    """Return unjustified unsized or out-of-ratio `Icon::new(...)` calls inside buttons."""
    violations: list[tuple[int, str]] = []
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return violations

    if FILE_OPT_OUT_RE.search(text):
        return violations

    lines = text.splitlines()
    seen: set[int] = set()

    def _record(char_pos: int, message: str) -> None:
        line_idx = text.count("\n", 0, char_pos)
        if line_idx in seen:
            return
        if lines[line_idx].lstrip().startswith("//"):
            return
        if _is_justified(lines, line_idx):
            return
        seen.add(line_idx)
        violations.append((line_idx + 1, message))

    for match in re.finditer(r"\b(?:gpui_ui_kit::)?IconButton::with_child\(", text):
        call_end = _balanced_call_end(text, match.end() - 1)
        args_text = text[match.start() : call_end]
        icon_match = ICON_NEW_RE.search(args_text)
        if icon_match is None:
            continue
        icon_abs_start = match.start() + icon_match.start()
        icon_slice = args_text[icon_match.start() :]
        size_match = ICON_EXPLICIT_SIZE_RE.search(icon_slice)
        if size_match is None:
            _record(
                icon_abs_start,
                "unsized Icon::new(...) inside IconButton::with_child — "
                "use Icon::for_icon_button(...) or an explicit size",
            )
            continue
        icon_tier = size_match.group(1) or size_match.group(2)
        if icon_tier is None:
            continue
        # Scan chained methods on the IconButton call (up to next `;` or sibling boundary).
        chain_tail = text[call_end : min(len(text), call_end + 400)]
        chain_tail = re.split(r";|\n\s*\.child(?:ren)?\(", chain_tail, maxsplit=1)[0]
        if ICON_BUTTON_CUSTOM_RE.search(chain_tail):
            continue
        btn_size_match = ICON_BUTTON_SIZE_RE.search(chain_tail)
        btn_tier = btn_size_match.group(1) if btn_size_match else "Md"
        icon_px = ICON_PX_BY_TIER[icon_tier]
        btn_px = ICON_BUTTON_PX_BY_TIER[btn_tier]
        ratio = icon_px / btn_px
        if ratio < ICON_RATIO_MIN or ratio > ICON_RATIO_MAX:
            _record(
                icon_abs_start,
                f"icon/button fill ratio {ratio:.2f} ({icon_px:.0f}px in IconButtonSize::{btn_tier} "
                f"{btn_px:.0f}px) outside [{ICON_RATIO_MIN:.2f}, {ICON_RATIO_MAX:.2f}] — "
                "use Icon::for_icon_button(...)",
            )

    for match in re.finditer(r"\.custom_icon_(?:left|right)\(", text):
        call_end = _balanced_call_end(text, match.end() - 1)
        args_text = text[match.start() : call_end]
        icon_match = ICON_NEW_RE.search(args_text)
        if icon_match is None:
            continue
        icon_abs_start = match.start() + icon_match.start()
        icon_slice = args_text[icon_match.start() :]
        if ICON_EXPLICIT_SIZE_RE.search(icon_slice) is None:
            _record(
                icon_abs_start,
                "unsized Icon::new(...) inside custom_icon_left/right — "
                "use Icon::for_button(...) or an explicit size",
            )

    violations.sort(key=lambda v: v[0])
    return violations


def collect_violations(
    repo_root: Path,
) -> dict[str, list[tuple[Path, int, str]] | list[tuple[Path, int, str, str]]]:
    """Collect all design-token and control-geometry guard violations."""
    px_findings: list[tuple[Path, int, str]] = []
    tb_findings: list[tuple[Path, int, str, str]] = []
    spacing_findings: list[tuple[Path, int, str]] = []
    color_findings: list[tuple[Path, int, str]] = []
    button_build_findings: list[tuple[Path, int, str]] = []
    custom_icon_btn_findings: list[tuple[Path, int, str]] = []
    icon_pairing_findings: list[tuple[Path, int, str]] = []
    tailwind_findings: list[tuple[Path, int, str]] = []
    for search in SEARCH_PATHS:
        search_abs = repo_root / search
        if not search_abs.is_dir():
            continue
        for rs in sorted(search_abs.rglob("*.rs")):
            rel = rs.relative_to(repo_root)
            if is_exempt(rel):
                continue
            for line_no, content in check_file(rs):
                px_findings.append((rel, line_no, content))
            for line_no, ctor, hint in check_text_builder(rs):
                tb_findings.append((rel, line_no, ctor, hint))
            for line_no, content in check_spacing(rs):
                spacing_findings.append((rel, line_no, content))
            for line_no, content in check_color(rs, rel):
                color_findings.append((rel, line_no, content))
            for line_no, content in check_button_build(rs):
                button_build_findings.append((rel, line_no, content))
            for line_no, content in check_icon_button_custom(rs):
                custom_icon_btn_findings.append((rel, line_no, content))
            for line_no, content in check_icon_pairing(rs):
                icon_pairing_findings.append((rel, line_no, content))
            for line_no, content in check_tailwind_bypass(rs):
                tailwind_findings.append((rel, line_no, content))
    return {
        "px": px_findings,
        "text_builder": tb_findings,
        "spacing": spacing_findings,
        "color": color_findings,
        "button_build": button_build_findings,
        "icon_button_custom": custom_icon_btn_findings,
        "icon_pairing": icon_pairing_findings,
        "tailwind": tailwind_findings,
    }


def _write_fixture(repo_root: Path, relative: str, content: str) -> None:
    path = repo_root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")


def run_self_test() -> int:
    """Exercise checker edge cases that are easy to regress with regex edits."""
    with tempfile.TemporaryDirectory() as tmp:
        repo_root = Path(tmp)
        (repo_root / "Cargo.toml").write_text("[workspace]\n", encoding="utf-8")
        _write_fixture(
            repo_root,
            "crates/app-gpui/components/bad.rs",
            """
use gpui::*;
use gpui_ui_kit::{Button, IconButton, IconButtonSize, Text, TextSize, TextWeight};

fn bad(theme: &Theme) {
    div().mt(px(-6.0));
    div().gap(gpui::px(.5));
    div().gap(rems(0.35));
    div().border_color(gpui::Rgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 });
    div().w(px(width));
    let _ = Text::new("caption")
        .line_height(rems(1.0))
        .size(TextSize::Xs)
        .color(theme.text_muted);
    let _ = Text::new("header")
        .weight(TextWeight::Semibold)
        .line_height(rems(1.0))
        .size(TextSize::Sm);
    let _ = Button::new("old", "Old")
        .build();
    let _ = IconButton::with_child("custom", Icon::new(IconName::X).xs())
        .size(IconButtonSize::Custom(24));
    let _ = IconButton::with_child("unsized", Icon::new(IconName::X))
        .size(IconButtonSize::Sm);
    let _ = IconButton::with_child("bad-ratio", Icon::new(IconName::X).xl())
        .size(IconButtonSize::Sm);
    let _ = Button::new("unsized-custom-icon", "Go")
        .custom_icon_left(Icon::new(IconName::Plus));
    div().gap_1().text_3xl();
}
""".lstrip(),
        )
        _write_fixture(
            repo_root,
            "crates/app-gpui/components/good.rs",
            """
use gpui::*;
use gpui_ui_kit::{Button, IconButton, IconButtonSize};

fn good() {
    // intentional: plugin graph label nudge is pixel-exact
    div().mt(px(-6.0));
    // intentional: legacy theme preview uses direct color sample
    div().border_color(gpui::Rgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 });
    div().w(px(width));
    // div().gap(px(12.0));
    let _ = IconButton::with_child("paired", Icon::for_icon_button(IconName::X, IconButtonSize::Sm))
        .size(IconButtonSize::Sm);
    let _ = IconButton::with_child("ok-ratio", Icon::new(IconName::X).small())
        .size(IconButtonSize::Sm);
    let _ = Button::new("ok-custom-icon", "Go")
        .custom_icon_left(Icon::for_button(IconName::Plus, ButtonSize::Sm));
    // intentional: test opt-out for custom size
    let _ = IconButton::with_child("opted-out", Icon::new(IconName::X).xs())
        .size(IconButtonSize::Custom(24));
}
""".lstrip(),
        )

        findings = collect_violations(repo_root)
        px_locations = {(p.as_posix(), line) for p, line, *_ in findings["px"]}
        tb_locations = {(p.as_posix(), line, ctor) for p, line, ctor, _ in findings["text_builder"]}  # type: ignore[misc]
        spacing_locations = {(p.as_posix(), line) for p, line, *_ in findings["spacing"]}
        color_locations = {(p.as_posix(), line) for p, line, *_ in findings["color"]}
        build_locations = {(p.as_posix(), line) for p, line, *_ in findings["button_build"]}
        custom_locations = {(p.as_posix(), line) for p, line, *_ in findings["icon_button_custom"]}
        pairing_locations = {(p.as_posix(), line) for p, line, *_ in findings["icon_pairing"]}
        tailwind_locations = {(p.as_posix(), line) for p, line, *_ in findings["tailwind"]}

        expected = {
            "px": {
                ("crates/app-gpui/components/bad.rs", 5),
                ("crates/app-gpui/components/bad.rs", 6),
            },
            "text_builder": {
                ("crates/app-gpui/components/bad.rs", 12, "Text::caption"),
                ("crates/app-gpui/components/bad.rs", 15, "Text::section_header"),
            },
            "spacing": {("crates/app-gpui/components/bad.rs", 7)},
            "color": {("crates/app-gpui/components/bad.rs", 8)},
            "button_build": {("crates/app-gpui/components/bad.rs", 19)},
            "icon_button_custom": {("crates/app-gpui/components/bad.rs", 21)},
            "icon_pairing": {
                ("crates/app-gpui/components/bad.rs", 22),
                ("crates/app-gpui/components/bad.rs", 24),
                ("crates/app-gpui/components/bad.rs", 27),
            },
            "tailwind": {("crates/app-gpui/components/bad.rs", 28)},
        }
        actual = {
            "px": px_locations,
            "text_builder": tb_locations,
            "spacing": spacing_locations,
            "color": color_locations,
            "button_build": build_locations,
            "icon_button_custom": custom_locations,
            "icon_pairing": pairing_locations,
            "tailwind": tailwind_locations,
        }
        failed = False
        for key, exp in expected.items():
            if actual[key] != exp:
                failed = True
                print(f"self-test failed for {key}", file=sys.stderr)
                print(f"  expected: {sorted(exp)}", file=sys.stderr)
                print(f"  actual:   {sorted(actual[key])}", file=sys.stderr)
        if failed:
            return 1
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run checker fixture tests instead of scanning the repository.",
    )
    parser.add_argument(
        "--repo-root",
        type=Path,
        default=Path.cwd(),
        help="Repository root (defaults to current working directory).",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return run_self_test()

    repo_root = args.repo_root.resolve()
    if not (repo_root / "Cargo.toml").is_file():
        print(f"error: {repo_root} does not look like the sotf repository root", file=sys.stderr)
        return 2

    findings = collect_violations(repo_root)
    if all(not items for items in findings.values()):
        return 0

    px_findings = findings["px"]
    tb_findings = findings["text_builder"]
    spacing_findings = findings["spacing"]
    color_findings = findings["color"]
    button_build_findings = findings["button_build"]
    custom_icon_btn_findings = findings["icon_button_custom"]
    icon_pairing_findings = findings["icon_pairing"]
    tailwind_findings = findings["tailwind"]

    for rel, line_no, content in px_findings:  # type: ignore[misc]
        print(f"{rel.as_posix()}:{line_no}: {content.strip()}")
    if px_findings:
        print(
            f"\nerror: {len(px_findings)} raw numeric px(...) call(s) outside the design-token allowlist "
            "without an `// intentional:` comment.",
            file=sys.stderr,
        )
        print(
            "Fix by either:\n"
            "  - migrating to a design token "
            "(Ds::from_cx + d.pad_x/d.gap/d.r_md/d.text_sm)\n"
            "  - or adding a `// intentional: [reason]` comment on the same line or within "
            f"{LOOKBACK_LINES} lines above (not crossing a blank line).",
            file=sys.stderr,
        )

    for rel, line_no, ctor, hint in tb_findings:  # type: ignore[misc]
        print(f"{rel.as_posix()}:{line_no}: manual {hint} chain — use {ctor}(...)")
    if tb_findings:
        print(
            f"\nerror: {len(tb_findings)} manual Text::new(..) builder chain(s) "
            "match a semantic constructor in `gpui_ui_kit::Text` / `Heading`.",
            file=sys.stderr,
        )
        print(
            "Fix by either:\n"
            "  - replacing the chain with the suggested constructor:\n"
            "      Text::caption / Text::eyebrow / Text::section_header / Text::label / "
            "Text::body / Heading::h4\n"
            "  - or adding a `// intentional: [reason]` comment on the same line or within "
            f"{LOOKBACK_LINES} lines above (not crossing a blank line).\n"
            "See crates/app-gpui/CLAUDE.md → 'Typography conventions' for the role → "
            "constructor map.",
            file=sys.stderr,
        )

    for rel, line_no, content in spacing_findings:  # type: ignore[misc]
        print(f"{rel.as_posix()}:{line_no}: {content.strip()}")
    if spacing_findings:
        print(
            f"\nerror: {len(spacing_findings)} raw rem spacing call(s) outside the design-token allowlist "
            "without an `// intentional:` comment.",
            file=sys.stderr,
        )
        print(
            "Fix by either:\n"
            "  - replacing gap/padding/margin rems(...) with Ds tokens "
            "(d.grid/d.gap/d.pad_x/...)\n"
            "  - or adding a `// intentional: [reason]` comment on the same line or within "
            f"{LOOKBACK_LINES} lines above (not crossing a blank line).",
            file=sys.stderr,
        )

    for rel, line_no, content in color_findings:  # type: ignore[misc]
        print(f"{rel.as_posix()}:{line_no}: {content.strip()}")
    if color_findings:
        print(
            f"\nerror: {len(color_findings)} raw UI color value(s) outside theme source files "
            "without an `// intentional:` comment.",
            file=sys.stderr,
        )
        print(
            "Fix by either:\n"
            "  - using semantic theme fields (theme.background/surface/border/text/accent/warning/"
            "error/success/info), theme.feedback.*, theme.plugin_palette.*, or "
            "Theme::with_opacity(...)\n"
            "  - moving reusable colors into the app theme source of truth\n"
            "  - or adding a `// intentional: [reason]` comment on the same line or within "
            f"{LOOKBACK_LINES} lines above (not crossing a blank line).",
            file=sys.stderr,
        )

    for rel, line_no, content in button_build_findings:  # type: ignore[misc]
        print(f"{rel.as_posix()}:{line_no}: {content.strip()}")
    if button_build_findings:
        print(
            f"\nerror: {len(button_build_findings)} Button/IconButton .build() bypass call(s) "
            "without an `// intentional:` comment.",
            file=sys.stderr,
        )
        print(
            "Fix by rendering `Button` / `IconButton` directly via `RenderOnce` "
            "using `.focus_handle(...)`, `.width(...)`, and `.on_click_event(...)`.",
            file=sys.stderr,
        )

    for rel, line_no, content in custom_icon_btn_findings:  # type: ignore[misc]
        print(f"{rel.as_posix()}:{line_no}: {content.strip()}")
    if custom_icon_btn_findings:
        print(
            f"\nerror: {len(custom_icon_btn_findings)} IconButtonSize::Custom(...) call(s) "
            "without an `// intentional:` comment.",
            file=sys.stderr,
        )
        print(
            "Fix by using a standard tier (`IconButtonSize::{Xs, Sm, Md, Lg, Xl}`) "
            "backed by `DesignSystem::control_heights`.",
            file=sys.stderr,
        )

    for rel, line_no, content in icon_pairing_findings:  # type: ignore[misc]
        print(f"{rel.as_posix()}:{line_no}: {content.strip()}")
    if icon_pairing_findings:
        print(
            f"\nerror: {len(icon_pairing_findings)} icon-in-button pairing violation(s) "
            "without an `// intentional:` comment.",
            file=sys.stderr,
        )
        print(
            "Fix by pairing icons with `Icon::for_icon_button(name, size)` or "
            "`Icon::for_button(name, size)` (or explicit `IconSize` inside [0.45, 0.72]).",
            file=sys.stderr,
        )

    for rel, line_no, content in tailwind_findings:  # type: ignore[misc]
        print(f"{rel.as_posix()}:{line_no}: {content.strip()}")
    if tailwind_findings:
        print(
            f"\nerror: {len(tailwind_findings)} Tailwind spacing/text utility call(s) bypassing `Ds` "
            "without an `// intentional:` comment.",
            file=sys.stderr,
        )
        print(
            "Fix by using `Ds` tokens (`d.grid`, `d.gap`, `d.pad_x`, `d.text_sm`, ...) "
            "or adding an `// intentional: [reason]` comment.",
            file=sys.stderr,
        )
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
