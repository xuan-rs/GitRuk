import os
import platform
import shutil
import subprocess
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

# Cargo has no hard memory cap, so keep peak memory low by compiling one crate
# at a time and trading some release optimization for lower memory usage.
LOW_MEMORY_CARGO_ENV = {
    "CARGO_BUILD_JOBS": "1",
    "CARGO_INCREMENTAL": "0",
    "CARGO_PROFILE_RELEASE_CODEGEN_UNITS": "16",
    "CARGO_PROFILE_RELEASE_LTO": "thin",
    "CARGO_PROFILE_RELEASE_OPT_LEVEL": "2",
}


def _resolve_command(args: list[str]) -> list[str]:
    """Resolve the executable path."""
    exe = shutil.which(args[0])
    if exe is None:
        raise FileNotFoundError(f"Executable not found in PATH: {args[0]}")
    return [exe, *args[1:]]


def _build_env() -> dict[str, str]:
    """Return the environment with low-memory Cargo defaults applied locally."""
    env = os.environ.copy()
    if not env.get("GITHUB_ACTIONS"):
        for key, value in LOW_MEMORY_CARGO_ENV.items():
            env.setdefault(key, value)
    return env


def _run(args: list[str], env: dict[str, str]) -> int:
    """Execute a command and return its exit code."""
    print(f"Running: {' '.join(args)}", flush=True)
    resolved = _resolve_command(args)
    return subprocess.run(
        args=resolved,
        cwd=REPO_ROOT,
        env=env,
        check=False,
    ).returncode


def _split_env(name: str) -> list[str]:
    raw = os.environ.get(name, "").strip()
    if not raw:
        return []
    return [item for item in raw.replace(",", " ").split() if item]


def _default_targets(_system: str) -> list[str | None]:
    # Local builds target the host toolchain; use GITRUK_TARGETS to cross-compile.
    return [None]


def _default_bundles(system: str) -> str:
    if system == "Windows":
        # Windows installers are NSIS only.
        return "nsis"
    if system == "Darwin":
        return "app,dmg"
    return "appimage,deb,rpm"


def _build_commands() -> list[list[str]]:
    """Return the build commands for the current host platform."""
    system = platform.system()
    targets = _split_env("GITRUK_TARGETS") or _default_targets(system)
    bundles = os.environ.get("GITRUK_BUNDLES", _default_bundles(system)).strip()

    commands: list[list[str]] = []
    for target in targets:
        args = ["npm", "run", "tauri", "build", "--"]
        if target and target.lower() != "default":
            args.extend(["--target", target])
        if bundles:
            args.extend(["--bundles", bundles])
        commands.append(args)
    return commands


def main() -> int:
    env = _build_env()
    for args in _build_commands():
        exit_code = _run(args, env)
        if exit_code != 0:
            print(f"Command failed with exit code {exit_code}: {' '.join(args)}", flush=True)
            return exit_code
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
