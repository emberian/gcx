# gcx - Gather Context

## Problem Statement

When working with AI assistants, you need to provide codebase context. The current `crawlxml.py`:
- Walks directory tree
- Hardcodes exclusions (.git, target, Cargo.lock, etc.)
- Outputs XML-like format: `<file name="path">contents</file>`

## Pain Points with Current Approach
1. **Hardcoded exclusions** - can't adapt to different projects
2. **No gitignore awareness** - have to manually skip ignored files
3. **No additional exclusion patterns** - "I want everything except gitignored AND this other file"
4. **No include patterns** - sometimes you only want certain files
5. **No output flexibility** - always XML, always to stdout

## Use Cases

### Primary Use Cases
1. **Full project dump** - everything not gitignored
2. **Selective dump** - only certain file types (*.rs, *.py, etc.)
3. **Exclusion on top of gitignore** - gitignore + exclude `secrets.yaml`
4. **Include patterns** - only files matching glob patterns
5. **Specific files** - just these 5 files I'm working on

### Secondary Use Cases
6. **Directory scoping** - only src/api/ subtree
7. **Depth limiting** - don't go deeper than N levels (for exploring)
8. **Size limiting** - skip files over N bytes (binary files, large JSON)
9. **Tree-only mode** - just show structure, no contents (for orientation)

## Design Principles

1. **Sensible defaults** - running `gcx` should Just Work
2. **Composable** - filters should stack logically
3. **Fast** - Rust + ignore crate for gitignore parsing
4. **Predictable** - same inputs = same outputs (sorted, deterministic)

## CLI Design

```
gcx [OPTIONS] [PATHS...]

PATHS:
  Files or directories to process (default: current directory)

OPTIONS:
  -e, --exclude <PATTERN>   Glob pattern to exclude (can repeat)
  -i, --include <PATTERN>   Glob pattern to include (can repeat, filters results)
  --no-gitignore            Don't respect .gitignore files
  --hidden                  Include hidden files (default: excluded)
  -d, --max-depth <N>       Maximum directory depth
  -s, --max-size <BYTES>    Skip files larger than this
  -t, --tree                Output tree structure only, no contents
  -o, --output <FILE>       Write to file instead of stdout
  --format <FORMAT>         Output format: xml (default), json, markdown
  -p, --prefix <PREFIX>     Prefix for file paths in output
```

## Filter Logic (Order of Operations)

```
1. Start with PATHS (or cwd if none)
2. Walk directory tree
3. EXCLUDE .git/ always (non-negotiable)
4. If --no-gitignore NOT set: apply .gitignore rules
5. If NOT --hidden: exclude dotfiles/dotdirs
6. Apply --exclude patterns
7. Apply --include patterns (if any specified, only matching files pass)
8. Apply --max-depth filter
9. Apply --max-size filter
10. Sort results deterministically
11. Output in specified format
```

## Output Formats

### XML (default)
```xml
<file name="src/main.rs">
fn main() {
    println!("Hello");
}
</file>
```

### JSON
```json
{"files": [{"path": "src/main.rs", "content": "fn main() {...}"}]}
```

### Markdown
```markdown
## src/main.rs
\`\`\`rs
fn main() {
    println!("Hello");
}
\`\`\`
```

### Tree (--tree flag)
```
src/
  main.rs
  lib.rs
  api/
    mod.rs
    handlers.rs
```

## Implementation Notes

### Crates to Use
- `clap` - CLI parsing (derive mode)
- `ignore` - gitignore + walk (by BurntSushi, used in ripgrep)
- `glob` or `globset` - pattern matching
- `serde` + `serde_json` - JSON output

### Key Decisions
1. **Always exclude .git** - never useful for context
2. **Default hidden=false** - most tools do this
3. **Default gitignore=true** - this is the main value-add
4. **Stable sort by path** - deterministic output
5. **UTF-8 with replacement** - don't fail on binary, just show lossy

## Example Invocations

```bash
# Everything in current project (respects .gitignore)
gcx

# Only Rust files
gcx -i "*.rs"

# Everything except tests
gcx -e "*_test.rs" -e "tests/"

# Just the src directory
gcx src/

# Specific files only
gcx src/main.rs src/lib.rs Cargo.toml

# Quick tree view
gcx --tree

# For Claude/GPT (markdown format)
gcx --format markdown -o context.md

# Everything including hidden, no gitignore
gcx --hidden --no-gitignore
```

## Non-Goals (Keep It Simple)

- No streaming/incremental output
- No parallel processing (files are small, simplicity > speed)
- No remote files
- No archive/compression
- No syntax highlighting
- No content transformation
