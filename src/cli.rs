//! The command: `leancell report.xlsx`.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::{Options, Report, shrink};

const HELP: &str = "\
leancell makes Excel files (.xlsx, .xlsm) smaller without changing what is in them. Values, formulas, formats, charts
and macros stay the same, and Excel opens the result as usual.

Usage:
  leancell FILE... [-o OUTPUT] [--fast] [--all-names] [--json]

Options:
  -o, --output FILE   where to write, for a single file (default: the name of FILE with -small)
      --fast          pack faster, for a file that is a little larger
      --all-names     remove the names of cells with formulas too: smaller, but openpyxl and pandas cannot read it
      --force         replace the output if it exists
      --json          print one JSON object for each file
  -h, --help          this text
  -V, --version       the version

The result is read back and compared with the original before it is written. If it would not be smaller, or if the file
has a digital signature, it is a copy of the original. The original is never changed.

Exit code: 0 if every file worked, 1 if some failed, 2 if the command is wrong.
";

struct Command {
    files: Vec<PathBuf>,
    output: Option<PathBuf>,
    options: Options,
    force: bool,
    json: bool,
}

/// Run the command with these arguments, without the name of the program, and return its exit code.
pub fn run(arguments: impl IntoIterator<Item = String>, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let arguments: Vec<String> = arguments.into_iter().collect();
    let asked = |short: &str, long: &str| arguments.iter().any(|a| a == short || a == long);
    if arguments.is_empty() || asked("-h", "--help") {
        let _ = out.write_all(HELP.as_bytes());
        return 0;
    }
    if asked("-V", "--version") {
        let _ = writeln!(out, "leancell {}", env!("CARGO_PKG_VERSION"));
        return 0;
    }
    let command = match parse(arguments) {
        Ok(command) => command,
        Err(message) => {
            let _ = writeln!(err, "leancell: {message}");
            return 2;
        }
    };
    let mut failed = false;
    for file in &command.files {
        let started = Instant::now();
        match one(file, &command) {
            Ok((output, report)) => {
                let seconds = started.elapsed().as_secs_f64();
                let line =
                    if command.json { json(file, &output, &report, seconds) } else { text(&output, &report, seconds) };
                let _ = writeln!(out, "{line}");
            }
            Err(message) => {
                failed = true;
                let _ = writeln!(err, "leancell: {}: {message}", file.display());
            }
        }
    }
    u8::from(failed)
}

/// The name of the result when none is given: `report.xlsx` becomes `report-small.xlsx`.
pub fn default_output(file: &Path) -> PathBuf {
    let mut name = file.file_stem().unwrap_or_default().to_os_string();
    name.push("-small");
    if let Some(extension) = file.extension() {
        name.push(".");
        name.push(extension);
    }
    file.with_file_name(name)
}

/// Shrink one file into another. The result takes its name only when it is complete.
pub fn shrink_file(file: &Path, output: &Path, options: &Options) -> Result<Report, crate::Error> {
    if fs::canonicalize(output).is_ok_and(|o| fs::canonicalize(file).is_ok_and(|i| i == o)) {
        return Err(crate::Error::Unsupported("the output must be another file".into()));
    }
    let (bytes, report) = shrink(&fs::read(file)?, options)?;
    let mut partial = output.file_name().unwrap_or_default().to_os_string();
    partial.push(format!(".{}.partial", std::process::id()));
    let partial = output.with_file_name(partial);
    let written = fs::write(&partial, bytes).and_then(|()| fs::rename(&partial, output));
    if written.is_err() {
        let _ = fs::remove_file(&partial);
    }
    written?;
    Ok(report)
}

fn one(file: &Path, command: &Command) -> Result<(PathBuf, Report), String> {
    let output = command.output.clone().unwrap_or_else(|| default_output(file));
    if output.exists() && !command.force {
        return Err(format!("{} exists; use --force to replace it", output.display()));
    }
    let report = shrink_file(file, &output, &command.options).map_err(|e| e.to_string())?;
    Ok((output, report))
}

fn parse(arguments: Vec<String>) -> Result<Command, String> {
    let mut command = Command { files: vec![], output: None, options: Options::default(), force: false, json: false };
    let mut rest = arguments.into_iter();
    while let Some(argument) = rest.next() {
        match argument.as_str() {
            "-o" | "--output" => {
                command.output = Some(rest.next().ok_or(format!("{argument} needs a value"))?.into());
            }
            "--fast" => command.options.fast = true,
            "--all-names" => command.options.all_names = true,
            "--force" => command.force = true,
            "--json" => command.json = true,
            other if other.starts_with('-') => return Err(format!("unknown option {other}; see --help")),
            _ => command.files.push(argument.into()),
        }
    }
    if command.files.is_empty() {
        return Err("name at least one file".into());
    }
    if command.output.is_some() && command.files.len() > 1 {
        return Err("--output works with a single file".into());
    }
    Ok(command)
}

fn text(output: &Path, report: &Report, seconds: f64) -> String {
    let change = 100.0 * (report.bytes_after as f64 / report.bytes_before as f64 - 1.0);
    let note = match report {
        Report { signed: true, .. } => ", signed, so it is a copy",
        Report { unchanged: true, .. } => ", already small, so it is a copy",
        _ => "",
    };
    let sizes = format!("{} -> {} bytes ({change:+.1}%)", report.bytes_before, report.bytes_after);
    format!("{}: {sizes}{note}, {seconds:.1} s", output.display())
}

fn json(file: &Path, output: &Path, report: &Report, seconds: f64) -> String {
    let quote = |path: &Path| {
        let mut quoted = String::from('"');
        for c in path.display().to_string().chars() {
            match c {
                '"' | '\\' => quoted.extend(['\\', c]),
                c if c < ' ' => quoted.push(' '),
                c => quoted.push(c),
            }
        }
        quoted + "\""
    };
    format!(
        "{{\"file\":{},\"output\":{},\"bytes_before\":{},\"bytes_after\":{},\"sheets\":{},\"sheets_kept\":{},\"signed\":{},\"unchanged\":{},\"seconds\":{seconds:.2}}}",
        quote(file),
        quote(output),
        report.bytes_before,
        report.bytes_after,
        report.sheets,
        report.sheets_kept,
        report.signed,
        report.unchanged,
    )
}
