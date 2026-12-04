#!/usr/bin/env python3
"""Assemble a macOS ``Deckstride.app`` bundle around an existing executable.

Runs on any platform so the bundle layout and Info.plist can be tested on Linux.
Icon conversion (``.icns``) and signing need macOS tools and stay in the workflow.
"""

import argparse
import os
from pathlib import Path
import plistlib
import re
import shutil
import sys

APP_NAME = "Deckstride"
EXECUTABLE = "deckstride"
DEFAULT_BUNDLE_ID = "com.dandaedre.deckstride"
MINIMUM_SYSTEM = "13.0"
VERSION_RE = re.compile(r"^\d+\.\d+\.\d+$")


def info_plist(version, bundle_id=DEFAULT_BUNDLE_ID, icon=True):
    """Return the Info.plist dictionary for ``version`` (MAJOR.MINOR.PATCH)."""
    if not VERSION_RE.match(version):
        raise ValueError(f"version must be MAJOR.MINOR.PATCH, got {version!r}")
    info = {
        "CFBundleDevelopmentRegion": "en",
        "CFBundleDisplayName": APP_NAME,
        "CFBundleExecutable": EXECUTABLE,
        "CFBundleIdentifier": bundle_id,
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleName": APP_NAME,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "LSApplicationCategoryType": "public.app-category.productivity",
        "LSMinimumSystemVersion": MINIMUM_SYSTEM,
        "NSHighResolutionCapable": True,
        "NSSupportsAutomaticGraphicsSwitching": True,
    }
    if icon:
        info["CFBundleIconFile"] = APP_NAME
    return info


def build_app(executable, version, output_dir, icns=None, bundle_id=DEFAULT_BUNDLE_ID):
    """Create ``output_dir/Deckstride.app``, replacing an earlier bundle there."""
    executable = Path(executable)
    if not executable.is_file():
        raise FileNotFoundError(f"executable not found: {executable}")
    plist = info_plist(version, bundle_id, icon=icns is not None)
    app = Path(output_dir) / f"{APP_NAME}.app"
    if app.exists():
        shutil.rmtree(app)
    macos = app / "Contents" / "MacOS"
    macos.mkdir(parents=True)
    target = macos / EXECUTABLE
    shutil.copyfile(executable, target)
    os.chmod(target, 0o755)
    if icns is not None:
        resources = app / "Contents" / "Resources"
        resources.mkdir()
        shutil.copyfile(icns, resources / f"{APP_NAME}.icns")
    with open(app / "Contents" / "Info.plist", "wb") as handle:
        plistlib.dump(plist, handle)
    (app / "Contents" / "PkgInfo").write_text("APPL????")
    return app


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("executable", help="macOS deckstride executable (universal or single-arch)")
    parser.add_argument("--version", required=True, help="bundle version, MAJOR.MINOR.PATCH")
    parser.add_argument("--output", required=True, help="directory receiving Deckstride.app")
    parser.add_argument("--icns", help="optional Deckstride.icns application icon")
    parser.add_argument("--bundle-id", default=DEFAULT_BUNDLE_ID)
    args = parser.parse_args(argv)
    try:
        app = build_app(args.executable, args.version, args.output, args.icns, args.bundle_id)
    except (OSError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    print(app)
    return 0


if __name__ == "__main__":
    sys.exit(main())
