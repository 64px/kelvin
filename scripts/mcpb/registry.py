#!/usr/bin/env python3
"""Write the official MCP registry entry (server.json) for one Kelvin release from its built .mcpb bundles.

usage: python3 -I scripts/mcpb/registry.py BUNDLE_DIR [--version X.Y.Z] [--out server.json]

BUNDLE_DIR holds Kelvin-macos-arm64.mcpb, Kelvin-linux-x86_64.mcpb and Kelvin-windows-x64.mcpb, the files that
go to the GitHub release `v<version>`. The script hashes each bundle, checks that its manifest names the version,
and writes the entry. It publishes nothing: `mcp-publisher publish` is a separate step that needs the owner's word.
"""
import argparse
import hashlib
import json
import pathlib
import sys
import tomllib
import zipfile

PLATFORMS = ["macos-arm64", "linux-x86_64", "windows-x64"]
DESCRIPTION = "MCP server for KiCad 10 files: open, edit, check and render schematics and PCBs, on disk or live."
REPOSITORY = "https://github.com/hridaya423/kelvin"


def workspace_version():
    manifest = tomllib.loads((pathlib.Path(__file__).resolve().parents[2] / "Cargo.toml").read_text())
    return manifest["workspace"]["package"]["version"]


def bundle_entry(bundle_dir, version, platform):
    path = bundle_dir / f"Kelvin-{platform}.mcpb"
    data = path.read_bytes()
    with zipfile.ZipFile(path) as archive:
        stated = json.loads(archive.read("manifest.json"))["version"]
    if stated != version:
        sys.exit(f"{path}: manifest says {stated}, the release is {version}")
    return {
        "registryType": "mcpb",
        "identifier": f"{REPOSITORY}/releases/download/v{version}/{path.name}",
        "fileSha256": hashlib.sha256(data).hexdigest(),
        "transport": {"type": "stdio"},
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("bundle_dir", type=pathlib.Path)
    parser.add_argument("--version", default=workspace_version())
    parser.add_argument("--out", type=pathlib.Path, default=pathlib.Path("server.json"))
    arguments = parser.parse_args()
    assert len(DESCRIPTION) <= 100, "the registry limits the description to 100 characters"
    entry = {
        "$schema": "https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json",
        "name": "io.github.hridaya423/kelvin",
        "title": "Kelvin",
        "description": DESCRIPTION,
        "version": arguments.version,
        "websiteUrl": f"{REPOSITORY}#agents",
        "repository": {"url": REPOSITORY, "source": "github"},
        "packages": [bundle_entry(arguments.bundle_dir, arguments.version, platform) for platform in PLATFORMS],
    }
    arguments.out.write_text(json.dumps(entry, indent=2) + "\n")
    print(arguments.out)


if __name__ == "__main__":
    main()
