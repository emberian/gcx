use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::{Parser, ValueEnum};
use globset::{Glob, GlobSet, GlobSetBuilder};
use ignore::WalkBuilder;
use serde::Serialize;

#[derive(Debug, Clone, ValueEnum)]
enum OutputFormat {
    Xml,
    Json,
    Markdown,
}

#[derive(Parser, Debug)]
#[command(name = "gcx")]
#[command(about = "Gather context from codebases for AI assistants")]
#[command(version)]
struct Args {
    /// Files or directories to process (default: current directory)
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,

    /// Glob pattern to exclude (can be repeated)
    #[arg(short = 'e', long = "exclude")]
    exclude: Vec<String>,

    /// Glob pattern to include - only matching files pass (can be repeated)
    #[arg(short = 'i', long = "include")]
    include: Vec<String>,

    /// Don't respect .gitignore files
    #[arg(long = "no-gitignore")]
    no_gitignore: bool,

    /// Include hidden files and directories
    #[arg(long = "hidden")]
    hidden: bool,

    /// Maximum directory depth to traverse
    #[arg(short = 'd', long = "max-depth")]
    max_depth: Option<usize>,

    /// Skip files larger than this many bytes
    #[arg(short = 's', long = "max-size")]
    max_size: Option<u64>,

    /// Output file tree structure only, no contents
    #[arg(short = 't', long = "tree")]
    tree: bool,

    /// Write output to file instead of stdout
    #[arg(short = 'o', long = "output")]
    output: Option<PathBuf>,

    /// Output format
    #[arg(long = "format", value_enum, default_value = "xml")]
    format: OutputFormat,

    /// Prefix to add to file paths in output
    #[arg(short = 'p', long = "prefix", default_value = "")]
    prefix: String,
}

#[derive(Debug, Clone, Serialize)]
struct FileEntry {
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
}

#[derive(Debug, Serialize)]
struct Output {
    files: Vec<FileEntry>,
}

fn build_globset(patterns: &[String]) -> Result<GlobSet, globset::Error> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let pat = if pattern.contains('/') || pattern.starts_with("**") {
            pattern.clone()
        } else {
            format!("**/{}", pattern)
        };
        builder.add(Glob::new(&pat)?);
    }
    builder.build()
}

fn collect_files(args: &Args) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    let exclude_set = build_globset(&args.exclude).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid exclude pattern: {}", e),
        )
    })?;

    let include_set = if args.include.is_empty() {
        None
    } else {
        Some(build_globset(&args.include).map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Invalid include pattern: {}", e),
            )
        })?)
    };

    for start_path in &args.paths {
        if start_path.is_file() {
            files.push(start_path.clone());
            continue;
        }

        let mut builder = WalkBuilder::new(start_path);
        builder
            .hidden(!args.hidden)
            .git_ignore(!args.no_gitignore)
            .git_global(!args.no_gitignore)
            .git_exclude(!args.no_gitignore);

        if let Some(depth) = args.max_depth {
            builder.max_depth(Some(depth));
        }

        for entry in builder.build() {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };

            if !entry.file_type().is_some_and(|ft| ft.is_file()) {
                continue;
            }

            let path = entry.path();

            if !args.exclude.is_empty() && exclude_set.is_match(path) {
                continue;
            }

            if let Some(ref inc_set) = include_set {
                if !inc_set.is_match(path) {
                    continue;
                }
            }

            if let Some(max_size) = args.max_size {
                if let Ok(metadata) = fs::metadata(path) {
                    if metadata.len() > max_size {
                        continue;
                    }
                }
            }

            files.push(path.to_path_buf());
        }
    }

    files.sort();
    files.dedup();

    Ok(files)
}

fn read_file_content(path: &Path) -> String {
    match fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) => format!("Error reading file: {}", e),
    }
}

fn format_path(path: &Path, prefix: &str) -> String {
    let path_str = path.display().to_string();
    let clean_path = path_str.strip_prefix("./").unwrap_or(&path_str);
    if prefix.is_empty() {
        clean_path.to_string()
    } else {
        format!("{}/{}", prefix.trim_end_matches('/'), clean_path)
    }
}

fn output_xml(files: &[FileEntry], writer: &mut dyn Write) -> io::Result<()> {
    for file in files {
        match &file.content {
            Some(content) => {
                writeln!(writer, "<file name=\"{}\">{}</file>", file.path, content)?;
            }
            None => {
                writeln!(writer, "<file name=\"{}\" />", file.path)?;
            }
        }
    }
    Ok(())
}

fn output_json(files: &[FileEntry], writer: &mut dyn Write) -> io::Result<()> {
    let output = Output {
        files: files.to_vec(),
    };
    serde_json::to_writer_pretty(writer, &output)?;
    Ok(())
}

fn get_extension(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or("")
}

fn output_markdown(files: &[FileEntry], writer: &mut dyn Write) -> io::Result<()> {
    for file in files {
        writeln!(writer, "## {}", file.path)?;
        if let Some(content) = &file.content {
            let ext = get_extension(&file.path);
            writeln!(writer, "```{}", ext)?;
            writeln!(writer, "{}", content)?;
            writeln!(writer, "```")?;
        }
        writeln!(writer)?;
    }
    Ok(())
}

fn output_tree(files: &[FileEntry], writer: &mut dyn Write) -> io::Result<()> {
    for file in files {
        let depth = file.path.matches('/').count();
        let indent = "  ".repeat(depth);
        let name = file.path.rsplit('/').next().unwrap_or(&file.path);
        writeln!(writer, "{}{}", indent, name)?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    let files = collect_files(&args)?;

    let entries: Vec<FileEntry> = files
        .iter()
        .map(|path| {
            let formatted_path = format_path(path, &args.prefix);
            let content = if args.tree {
                None
            } else {
                Some(read_file_content(path))
            };
            FileEntry {
                path: formatted_path,
                content,
            }
        })
        .collect();

    let mut output: Box<dyn Write> = match &args.output {
        Some(path) => Box::new(fs::File::create(path)?),
        None => Box::new(io::stdout()),
    };

    if args.tree {
        output_tree(&entries, &mut output)?;
    } else {
        match args.format {
            OutputFormat::Xml => output_xml(&entries, &mut output)?,
            OutputFormat::Json => output_json(&entries, &mut output)?,
            OutputFormat::Markdown => output_markdown(&entries, &mut output)?,
        }
    }

    Ok(())
}
