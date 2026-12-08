use crate::formatter::PythonFormatConfig;
use anyhow::Result;
use std::path::Path;

pub(crate) fn resolve_python_format_config(
    input_dir: &Path,
    ruff_config: Option<&Path>,
) -> Result<PythonFormatConfig> {
    Ok(PythonFormatConfig::new(
        input_dir.to_path_buf(),
        ruff_config.map(Path::to_path_buf),
    ))
}
