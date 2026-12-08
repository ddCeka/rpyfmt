use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ConfiguredLineEnding {
    #[default]
    Auto,
    Lf,
    CrLf,
    Native,
}

#[derive(Clone, Debug, Default)]
pub struct PythonFormatterSettings;

#[derive(Clone, Debug, Default)]
pub struct PythonFormatConfig {
    root: PathBuf,
    config_path: Option<PathBuf>,
}

impl PythonFormatConfig {
    pub fn new(root: PathBuf, config_path: Option<PathBuf>) -> Self {
        Self { root, config_path }
    }
}

fn invoke_ruff_cli(source: &str, config: &PythonFormatConfig) -> Result<String> {
    let mut cmd = Command::new("ruff");
    cmd.args(["format", "--stdin-filename", "rpyfmt.py", "-"]);

    if config.root.is_dir() {
        cmd.current_dir(&config.root);
    }

    if let Some(cfg) = &config.config_path {
        cmd.arg("--config").arg(cfg);
    }

    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to execute `ruff` CLI (is `pkg install ruff` installed?)")?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(source.as_bytes())?;
    }

    let output = child.wait_with_output()?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        bail!("Ruff CLI failed to format Python source: {err}");
    }

    String::from_utf8(output.stdout).context("Ruff returned invalid UTF-8")
}

pub fn format_python_block(source: &str, config: &PythonFormatConfig) -> String {
    if source.trim().is_empty() {
        return source.to_string();
    }

    let base_indent = base_leading_indent(source);
    let dedented = strip_leading_indent(source, &base_indent);

    let formatted = match invoke_ruff_cli(&dedented, config) {
        Ok(printed) => printed.trim_end_matches('\n').to_string(),
        Err(_) => return source.to_string(),
    };
    let formatted = normalize_standalone_multiline_strings(&formatted);

    if base_indent.is_empty() {
        formatted
    } else {
        restore_leading_indent(&formatted, &base_indent)
    }
}

pub fn format_python_file(source: &str, config: &PythonFormatConfig) -> Result<String> {
    invoke_ruff_cli(source, config)
}

fn base_leading_indent(source: &str) -> String {
    source
        .lines()
        .find(|line| !line.trim().is_empty())
        .map(leading_whitespace)
        .unwrap_or_default()
}

fn leading_whitespace(line: &str) -> String {
    line.chars()
        .take_while(|char| char.is_ascii_whitespace())
        .collect()
}

fn strip_leading_indent(source: &str, indent: &str) -> String {
    if indent.is_empty() {
        return source.to_string();
    }

    let mut out = String::with_capacity(source.len());
    for (index, line) in source.lines().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        match line.strip_prefix(indent) {
            Some(stripped) if !line.trim().is_empty() => out.push_str(stripped),
            _ => out.push_str(line),
        }
    }
    out
}

fn restore_leading_indent(source: &str, indent: &str) -> String {
    let mut out = String::with_capacity(source.len() + indent.len() * source.lines().count());
    for (index, line) in source.lines().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        if !line.is_empty() {
            out.push_str(indent);
            out.push_str(line);
        }
    }
    out
}

fn normalize_standalone_multiline_strings(source: &str) -> String {
    let mut lines = source.lines().map(str::to_string).collect::<Vec<_>>();
    let mut index = 0;

    while index < lines.len() {
        let Some(delimiter) = standalone_triple_quote_delimiter(&lines[index]) else {
            index += 1;
            continue;
        };

        let Some(end_index) =
            (index + 1..lines.len()).find(|line_index| lines[*line_index].trim() == delimiter)
        else {
            index += 1;
            continue;
        };

        let common_indent = lines[index + 1..end_index]
            .iter()
            .filter(|line| !line.trim().is_empty())
            .map(|line| leading_whitespace(line).len())
            .min();

        if let Some(common_indent) = common_indent {
            let indent = " ".repeat(common_indent);
            for line in &mut lines[index + 1..end_index] {
                if !line.trim().is_empty() {
                    *line = line.strip_prefix(&indent).unwrap_or(line).to_string();
                }
            }
            lines[end_index] = lines[end_index]
                .strip_prefix(&indent)
                .unwrap_or(&lines[end_index])
                .to_string();
        }

        index = end_index + 1;
    }

    lines.join("\n")
}

fn standalone_triple_quote_delimiter(line: &str) -> Option<&'static str> {
    let trimmed = line.trim();
    if matches!(
        trimmed,
        "\"\"\"" | "r\"\"\"" | "R\"\"\"" | "u\"\"\"" | "U\"\"\""
    ) {
        Some("\"\"\"")
    } else if matches!(trimmed, "'''" | "r'''" | "R'''" | "u'''" | "U'''") {
        Some("'''")
    } else {
        None
    }
}
