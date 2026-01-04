#!/usr/bin/env python3
import os
import argparse

def crawl_directory(directory):
    for root, dirs, files in os.walk(directory):
        # Remove '.git' directories from the list to avoid traversing them
        if '.git' in dirs:
            dirs.remove('.git')
        if 'target' in dirs:
            dirs.remove('target')
        if 'Cargo.lock' in files:
            files.remove('Cargo.lock')
        if 'trusted_setup_4096.json' in files:
            files.remove('trusted_setup_4096.json')
        for filename in files:
            # Skip '.DS_Store' files
            if filename == '.DS_Store':
                continue
            full_path = os.path.join(root, filename)
            rel_path = os.path.relpath(full_path, directory)
            try:
                with open(full_path, encoding='utf-8', errors='replace') as f:
                    contents = f.read()
            except Exception as e:
                contents = f'Error reading file: {e}'
            yield rel_path, contents

def main():
    parser = argparse.ArgumentParser(
        description="Crawl a directory and output file contents with XML-like tags."
    )
    parser.add_argument(
        '-d', '--directory',
        default='.',
        help="Directory to crawl (default: current directory)"
    )
    parser.add_argument(
        '-p', '--prefix',
        default='',
        help="Prefix to add to the relative file paths"
    )
    args = parser.parse_args()

    directory = args.directory
    prefix = args.prefix
    if prefix:
        prefix += '/'

    for rel_path, contents in crawl_directory(directory):
        print(f'<file name="{prefix}{rel_path}">{contents}</file>')

if __name__ == '__main__':
    main()
