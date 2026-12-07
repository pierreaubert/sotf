"""Check shipped x86_64 CPU contracts without linking target binaries.

Run with ./venv/bin/python scripts/check-linux-cpu-baseline.py.
"""

import pathlib
import subprocess
import tomllib

SHIPPED_X86_64_TARGETS = (
    "x86_64-unknown-linux-gnu",
    "x86_64-unknown-linux-musl",
    "x86_64-pc-windows-msvc",
    "x86_64-pc-windows-gnullvm",
)


def check_target(root: pathlib.Path, config: dict, target: str) -> None:
    flags = config.get("target", {}).get(target, {}).get("rustflags")
    if flags is None:
        flags = config.get("build", {}).get("rustflags", [])
    # Compare with rustc's own baseline, including implied features. No target
    # standard library or cross linker is needed for --print cfg.
    command = ["rustc", "--target", target, "--print", "cfg"]

    def features(arguments: list[str]) -> set[str]:
        result = subprocess.run(
            command + arguments, cwd=root, check=True, capture_output=True, text=True
        )
        return {
            line
            for line in result.stdout.splitlines()
            if line.startswith("target_feature=")
            and line != 'target_feature="crt-static"'
        }

    baseline = features(["-C", "target-cpu=x86-64-v2"])
    configured = features(flags)
    extra = configured - baseline
    if extra:
        raise SystemExit(
            f"{target} requires unsupported CPU features beyond x86-64-v2: "
            + ", ".join(sorted(extra))
        )
    print(f"{target}: configured CPU features stay within x86-64-v2")


def main() -> None:
    root = pathlib.Path(__file__).resolve().parent.parent
    config = tomllib.loads((root / ".cargo/config.toml").read_text())
    for target in SHIPPED_X86_64_TARGETS:
        check_target(root, config, target)


if __name__ == "__main__":
    main()
