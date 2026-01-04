# gcx

Gather context from codebases for AI assistants.

## Installation

```bash
cargo install --path .
```

## Usage

```bash
gcx [OPTIONS] [PATHS...]
```

By default, `gcx` outputs all non-gitignored files in XML format to stdout.

## Examples

```bash
# Everything in current directory (respects .gitignore)
gcx

# Only Rust files
gcx -i "*.rs"

# Everything except lock files
gcx -e "*.lock"

# Combine filters
gcx -i "*.rs" -e "*_test.rs"

# Specific files only
gcx src/main.rs Cargo.toml

# Quick tree view (no contents)
gcx --tree

# Markdown output for LLMs
gcx --format markdown

# JSON output
gcx --format json

# Write to file
gcx -o context.xml

# Add path prefix
gcx -p my-project

# Limit depth
gcx -d 2

# Skip large files (bytes)
gcx -s 10000

# Include hidden files
gcx --hidden

# Ignore .gitignore rules
gcx --no-gitignore
```

## Options

| Option | Description |
|--------|-------------|
| `-i, --include <PATTERN>` | Only include files matching glob (repeatable) |
| `-e, --exclude <PATTERN>` | Exclude files matching glob (repeatable) |
| `-t, --tree` | Output file tree only, no contents |
| `--format <FORMAT>` | Output format: `xml`, `json`, `markdown` |
| `-o, --output <FILE>` | Write to file instead of stdout |
| `-p, --prefix <PREFIX>` | Prefix for file paths in output |
| `-d, --max-depth <N>` | Maximum directory depth |
| `-s, --max-size <BYTES>` | Skip files larger than N bytes |
| `--hidden` | Include hidden files |
| `--no-gitignore` | Don't respect .gitignore |

## Output Formats

**XML** (default):
```xml
<file name="src/main.rs">fn main() { ... }</file>
```

**JSON**:
```json
{"files": [{"path": "src/main.rs", "content": "..."}]}
```

**Markdown**:
~~~markdown
## src/main.rs
```rs
fn main() { ... }
```
~~~
