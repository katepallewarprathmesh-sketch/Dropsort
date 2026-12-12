#!/usr/bin/env python3
"""Stage exactly the installers emitted by the desktop build matrix."""
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path


def stage(source: Path, destination: Path, tag: str, version: str) -> list[Path]:
    if tag != f"v{version}" or not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        raise ValueError("Release tag must match the desktop app version")
    expected = {
        'dropsort-windows-x64': (r'DropSort_.*(?:setup|installer|install).*\.exe',),
        'dropsort-macos-apple-silicon': (r'DropSort_.*aarch64\.dmg',),
        'dropsort-macos-intel': (r'DropSort_.*x64\.dmg',),
        'dropsort-linux-x64': (r'DropSort_.*\.deb', r'DropSort_.*\.AppImage'),
    }
    selected = []
    for folder, patterns in expected.items():
        path = source / folder
        if not path.is_dir():
            raise ValueError(f'Missing artifact: {folder}')
        files = [p for p in path.rglob('*') if p.is_file()]
        for pattern in patterns:
            matches = [p for p in files if re.fullmatch(pattern, p.name, re.IGNORECASE)]
            if len(matches) != 1 or matches[0].stat().st_size == 0:
                raise ValueError(f'Expected exactly one non-empty {pattern} in {folder}')
            selected.append(matches[0])
    if len({p.name.lower() for p in selected}) != len(selected):
        raise ValueError('Installer filenames must be unique')
    destination.mkdir(parents=True, exist_ok=False)
    hashes = []
    for src in selected:
        dst = destination / src.name
        shutil.copyfile(src, dst)
        h = hashlib.sha256()
        with dst.open('rb') as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b''):
                h.update(chunk)
        hashes.append(f'{h.hexdigest()}  {dst.name}')
    (destination / 'SHA256SUMS.txt').write_text('\n'.join(hashes) + '\n')
    return selected


if __name__ == '__main__':
    try:
        config = json.loads(Path('desktop/src-tauri/tauri.conf.json').read_text())
        staged = stage(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], config['version'])
        for item in staged:
            print(f'Staged {item.name}')
    except (OSError, ValueError, KeyError, IndexError) as exc:
        sys.exit(f'Release validation failed: {exc}')
