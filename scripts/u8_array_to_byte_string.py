#!/usr/bin/env python3
"""
Convert a Rust u8 array literal (e.g., "[72, 101, 0x6c, 0x6c, 111, 0x99]")
into a Python bytes literal (e.g., b"Hello\\x99"), using ASCII characters where
possible and hex escapes otherwise.

Usage examples:
  python3 scripts/u8_array_to_byte_string.py "[72, 101, 108, 108, 111, 0x99]"
  echo "[0x48, 0x65, 0x6c, 0x6c, 111]" | python3 scripts/u8_array_to_byte_string.py
"""

import argparse
import sys
from typing import List


def parse_rust_u8_array(array_literal: str) -> List[int]:
    """Parse a Rust-style u8 array literal into a list of integers.

    Supports decimal (e.g., 12), hex (0xFF), octal (0o77) and binary (0b1010).
    Underscores as digit separators are allowed. Whitespace is ignored.
    """
    text = array_literal.strip()
    if not (text.startswith("[") and text.endswith("]")):
        raise ValueError("Input must be a Rust u8 array literal, e.g., [12, 0x99]")

    inner = text[1:-1].strip()
    # Handle empty array
    if inner == "":
        return []

    items = [part.strip() for part in inner.split(",")]
    values: List[int] = []
    for item in items:
        if item == "":
            # Allow trailing commas like [1,2,]
            continue
        token = item.replace("_", "")

        base = 10
        if token.lower().startswith("0x"):
            base = 16
            token_num = token[2:]
        elif token.lower().startswith("0o"):
            base = 8
            token_num = token[2:]
        elif token.lower().startswith("0b"):
            base = 2
            token_num = token[2:]
        else:
            token_num = token

        try:
            value = int(token_num, base)
        except ValueError as exc:
            raise ValueError(f"Invalid numeric literal: {item!r}") from exc

        if not (0 <= value <= 255):
            raise ValueError(f"Value out of range for u8 (0..=255): {value}")

        values.append(value)

    return values


def to_python_bytes_literal(data: List[int]) -> str:
    """Render a list of byte values as a Python bytes literal.

    - Printable ASCII (0x20..0x7E) is emitted as-is, except backslash and
      double-quote which are escaped.
    - Common control characters are escaped as \\n, \\r, \\t.
    - Everything else is emitted as \\xHH (lowercase hex).
    """
    parts: List[str] = []
    for byte_value in data:
        b = int(byte_value)
        if b == 0x5C:  # backslash
            parts.append("\\\\")
        elif b == 0x22:  # double quote
            parts.append("\\\"")
        elif b == 0x0A:  # newline
            parts.append("\\n")
        elif b == 0x0D:  # carriage return
            parts.append("\\r")
        elif b == 0x09:  # tab
            parts.append("\\t")
        elif 0x20 <= b <= 0x7E:  # printable ASCII range
            parts.append(chr(b))
        else:
            parts.append(f"\\x{b:02x}")

    return "b\"" + "".join(parts) + "\""


def main(argv: List[str]) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "Convert a Rust u8 array literal into a Python bytes literal. "
            "Example: [72,101,108,108,111,0x99] -> b\"Hello\\x99\""
        )
    )
    parser.add_argument(
        "array",
        nargs="?",
        help="Rust u8 array literal, e.g. [12, 13, 0x99]. If omitted, read from stdin.",
    )

    args = parser.parse_args(argv)
    input_text: str

    if args.array is not None:
        input_text = args.array
    else:
        input_text = sys.stdin.read()
        if not input_text:
            parser.error("no input provided on stdin and no argument given")

    try:
        values = parse_rust_u8_array(input_text)
    except ValueError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2

    literal = to_python_bytes_literal(values)
    print(literal)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))


