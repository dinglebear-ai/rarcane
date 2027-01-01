#!/usr/bin/env python3
"""Resolve a root Cargo package's direct or inherited release version."""
import pathlib
import sys
import tomllib


def cargo_version(path: pathlib.Path) -> str:
    with path.open('rb') as manifest:
        data = tomllib.load(manifest)
    value = data['package']['version']
    if isinstance(value, dict) and value.get('workspace') is True:
        value = data['workspace']['package']['version']
    if not isinstance(value, str) or not value.strip():
        raise ValueError('Cargo package version must be a nonempty string')
    return value


if __name__ == '__main__':
    try:
        print(cargo_version(pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else 'Cargo.toml')))
    except (OSError, KeyError, ValueError) as error:
        sys.exit(f'Cannot resolve Cargo version: {error}')
