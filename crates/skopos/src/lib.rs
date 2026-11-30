//! The commands of the `skopos` command line tool.
//!
//! [`run`] reads the arguments, runs one command and gives the exit code.
//! It does not touch files or the terminal itself: it asks a [`Host`] to do
//! that. `skopos-core` does all the other work.
//!
//! Two programs use this library with the same arguments, output and exit
//! codes:
//!
//! - the `skopos` binary of this crate, with a host that uses the standard
//!   library;
//! - the `skopos` command of the npm package `@openskopos/cli`, through the
//!   WebAssembly build in `crates/skopos-wasm`, with a host that uses Node.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use skopos_core::export::{self, Options, Tool};
use skopos_core::fix::{fix_all, Fix};
use skopos_core::markdown::Fill;
use skopos_core::render::{self, HtmlOptions, TerminalOptions};
use skopos_core::{
    assign_ids_with, check, compact, diff, history, markdown, merge, parse, search, write, Format,
    Problem, Value,
};

/// The file system and the terminal, as the commands see them.
///
/// Each method does one simple operation, with no logic of its own. An
/// error from a method is shown to the user with its `Display` text.
pub trait Host {
    /// Reads the bytes of a file.
    fn read(&mut self, path: &Path) -> io::Result<Vec<u8>>;
    /// Writes a file. The file is made if it does not exist, and replaced if
    /// it does.
    fn write(&mut self, path: &Path, text: &str) -> io::Result<()>;
    /// Writes raw bytes to a file, creating or replacing it.
    fn write_bytes(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    /// True if a file or folder exists at the path.
    fn exists(&mut self, path: &Path) -> bool;
    /// True if the path is a folder.
    fn is_dir(&mut self, path: &Path) -> bool;
    /// The names of the files and folders in a folder, in any order.
    fn read_dir(&mut self, path: &Path) -> io::Result<Vec<String>>;
    /// Makes a folder and the folders above it that do not exist.
    fn create_dir_all(&mut self, path: &Path) -> io::Result<()>;
    /// Removes a file.
    fn remove_file(&mut self, path: &Path) -> io::Result<()>;
    /// Removes an empty folder.
    fn remove_dir(&mut self, path: &Path) -> io::Result<()>;
    /// Writes text to standard output.
    fn stdout(&mut self, text: &str) -> io::Result<()>;
    /// Writes text to standard error.
    fn stderr(&mut self, text: &str);
    /// True if text for this stream can have colors.
    fn color(&mut self, stream: Stream) -> bool;
    /// The current time and a new artifact ID, for a Markdown file that has
    /// neither.
    fn fill(&mut self) -> Fill;
}

/// An output stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

#[derive(Parser)]
#[command(
    name = "skopos",
    version,
    about = "Check, format, convert, import, export, compare, trace, merge, compact, search and render OpenSkopos documents"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check documents against the schema and the rules of the specification.
    ///
    /// Pass files or folders (folders are searched recursively for
    /// `*.skopos.json`, `*.skopos.yaml`, and `*.skopos.yml` files).
    ///
    /// The exit code is 1 if a document has a problem. With --json, each
    /// problem has a hint for people, and a fix when the fix needs no choice.
    /// Combine `--fmt`, `--ids`, and `--conflicts` (or pass `--all` to enable
    /// all three) to run every check in one command.
    Check {
        /// JSON, YAML, or Markdown files, or folders containing OpenSkopos files
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Write the problems as JSON
        #[arg(long)]
        json: bool,
        /// Apply the fixes that need no choice, such as a counter that is too
        /// low, and write each JSON or YAML file again. With `--ids` or `--all`,
        /// also assigns missing IDs. With `--fmt` or `--all`, also formats files.
        #[arg(long)]
        fix: bool,
        /// Also check that JSON and YAML files are in canonical key order and layout
        #[arg(long)]
        fmt: bool,
        /// Also check for missing document, participant, or item IDs and
        /// unresolved participant names
        #[arg(long)]
        ids: bool,
        /// Also fail if any document has open merge or term conflicts
        #[arg(long)]
        conflicts: bool,
        /// Run all checks: schema and rules, `--fmt`, `--ids`, and `--conflicts`
        #[arg(long)]
        all: bool,
    },
    /// Write documents again in the canonical key order and layout.
    Fmt {
        /// JSON or YAML files, or folders containing OpenSkopos files. Each file keeps its format.
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Change no files. Name each file that is not in the canonical
        /// layout, and exit with 1 if there is one.
        #[arg(long)]
        check: bool,
    },
    /// Convert a document between JSON, YAML and Markdown.
    Convert {
        /// A JSON, YAML or Markdown file
        file: PathBuf,
        /// The format to write
        #[arg(long, value_enum)]
        to: Target,
        /// The file to write. Without it, the document goes to standard output.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// For Markdown: another document to copy material from, such as a
        /// pinned glossary (section 10.7 of the specification). Give it once
        /// for each document.
        #[arg(long = "input", value_name = "FILE")]
        inputs: Vec<PathBuf>,
    },
    /// Read an edited Markdown file of a stored version, and write the
    /// version to store (section 10.8 of the specification).
    ///
    /// If the stored version is final and the content changed, the result is
    /// the next version as a draft. If it is final and the content did not
    /// change, the result is the stored version. If it is a draft, the file
    /// replaces it and it keeps its version number.
    Import {
        /// The edited Markdown file
        file: PathBuf,
        /// The stored version, as JSON or YAML
        #[arg(long, value_name = "FILE")]
        stored: PathBuf,
        /// The file to write, as JSON or YAML. Without it, the document goes
        /// to standard output in the format of the stored version.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Give an ID to the document, participants, and items that have none, and
    /// update id_counters.
    ///
    /// A document, participant, or item has no ID if its `id` is absent, null,
    /// or empty. Existing non-empty IDs are never overwritten. Unambiguous
    /// participant names in fields such as `decider`, `owner`, or `approver`
    /// resolve to their assigned `P<n>` IDs. A changed file is written in the
    /// canonical layout.
    Ids {
        /// JSON or YAML files, or folders containing OpenSkopos files
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Change no files. Name each file that needs IDs or has a counter that
        /// is too low, and exit with 1 if there is one.
        #[arg(long)]
        check: bool,
    },
    /// Export a document to the files of a spec-driven development tool.
    ///
    /// Only accepted items are exported. Each item keeps its reference
    /// string. Items with no place in the tool are named in a "Not exported"
    /// note. See docs/exporters.md.
    Export {
        /// The document to export
        file: PathBuf,
        /// The tool
        #[arg(long, value_enum)]
        to: ExportTool,
        /// The root folder of the project. The tool's folders go inside it.
        #[arg(short, long, default_value = ".")]
        output: PathBuf,
        /// The name of the change or feature. Without it, the name comes from
        /// the title.
        #[arg(long)]
        name: Option<String>,
        /// Spec Kit only: the feature number. Without it, skopos uses the
        /// number of the feature folder with the same name, or the next free
        /// number in specs/.
        #[arg(long)]
        number: Option<u32>,
        /// Write over files that exist
        #[arg(long)]
        force: bool,
        /// Write no files. Name the files and the items that are not exported.
        #[arg(long)]
        dry_run: bool,
    },
    /// Show the items that were added, changed, dropped and superseded
    /// between two versions, by item ID.
    Diff {
        /// The old version
        old: PathBuf,
        /// The new version
        new: PathBuf,
        /// Write the difference as JSON
        #[arg(long)]
        json: bool,
    },
    /// Read versions of one or more artifacts and show what each version
    /// decided, then the items in force now.
    ///
    /// Give the files in any order. A missing version is a warning. An
    /// artifact that has another one as an input comes after it.
    History {
        /// JSON, YAML or Markdown files
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Show only the versions after this version number
        #[arg(long, value_name = "VERSION")]
        since: Option<u64>,
        /// Write the history as JSON
        #[arg(long)]
        json: bool,
    },
    /// Show the life of one item across versions and artifacts, and what
    /// replaced it and why.
    Trace {
        /// A reference string such as pa_2Xc5Rv8Tn1Mb4Kz7#FR2, or an item ID
        /// such as FR2 if only one artifact has it
        reference: String,
        /// JSON, YAML or Markdown files
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Write the life of the item as JSON
        #[arg(long)]
        json: bool,
    },
    /// Merge two documents into the next version of the first one.
    ///
    /// The result has the other document as an input parent. A conflict
    /// keeps both items as proposed, with a contradicts ref between them, so
    /// the result is always a valid document. Without --base or --pair,
    /// items of the same type with similar text are paired.
    Merge {
        /// The document to continue: the result is its next version
        main: PathBuf,
        /// The document to merge into it
        other: PathBuf,
        /// The common earlier version. Items then pair by ID, and a change
        /// that only one side made merges by itself.
        #[arg(long, value_name = "FILE")]
        base: Option<PathBuf>,
        /// Two items that are the same item, as MAIN_ID=OTHER_ID. Give it
        /// once for each pair. No other items pair.
        #[arg(long = "pair", value_name = "MAIN_ID=OTHER_ID")]
        pairs: Vec<String>,
        /// The file to write. Without it, the document goes to standard
        /// output in the format of main.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Write the whole result as JSON: the document, the pairs, the
        /// conflicts and the renamed items
        #[arg(long)]
        json: bool,
    },
    /// Compact the documents of one area into their current state.
    ///
    /// Give every version of each artifact. The items that are in force or
    /// proposed go into one draft per kind: the next version when a kind has
    /// one artifact, or a new artifact with derived_from refs when it has
    /// several. Terms go to the glossary draft. Rejected, superseded and
    /// settled items are left out and listed. No file moves.
    Compact {
        /// JSON or YAML files: every version of each artifact of the area
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Read-only files from other areas, used to detect cross-area
        /// supersession without compacting them
        #[arg(long = "context", value_name = "FILE")]
        context: Vec<PathBuf>,
        /// Write each draft to this folder as <kind>.skopos.json, plus
        /// archive.skopos.jsonl.zst containing the compacted source documents.
        /// Without it, nothing is written
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
        /// Also write a Zstandard-compressed JSON Lines archive
        /// (`.skopos.jsonl.zst`) of the input documents to this path. When
        /// `--out` is set without `--archive`, writes `<DIR>/archive.skopos.jsonl.zst`
        #[arg(long, value_name = "FILE")]
        archive: Option<PathBuf>,
        /// Write the whole result as JSON: the drafts, the items left out
        /// and the conflicts
        #[arg(long)]
        json: bool,
    },
    /// Search current OpenSkopos documents and `.skopos.jsonl.zst` archives.
    ///
    /// Searches JSON, YAML, and Markdown documents alongside `.skopos.jsonl.zst`
    /// and `.jsonl` archives. Pass files or folders (folders are searched
    /// recursively for OpenSkopos files and `.skopos.jsonl.zst` archives). Each
    /// matching item appears once with its newest known version, tagged
    /// `[current]` or `[archive]`.
    Search {
        /// Word or phrase to search for, ignoring case
        query: String,
        /// Current documents (`.json`, `.yaml`, `.yml`, `.md`), archives
        /// (`.skopos.jsonl.zst`, `.jsonl`), or folders containing them
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Write the search result as JSON
        #[arg(long)]
        json: bool,
    },
    /// List the conflicts of one or more merged documents that are still open.
    ///
    /// The exit code is 1 while a conflict is open.
    Conflicts {
        /// One or more documents, or folders containing OpenSkopos files
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Write the conflicts as JSON
        #[arg(long)]
        json: bool,
    },
    /// Accept an item of an open conflict and reject the other item of its
    /// pair. The file is written again.
    Resolve {
        /// A merged document, as JSON or YAML
        file: PathBuf,
        /// The ID of the item to accept
        id: String,
    },
    /// Show a document for people: as text in the terminal, or as HTML.
    ///
    /// The view has the title and summary, one line for each item with its
    /// ID, and the details of each item. With --previous, it also marks the
    /// items that were added and changed, shows the changed words, and lists
    /// the items that were removed.
    ///
    /// The text has colors only in a terminal. In a pipe, a file, or with
    /// NO_COLOR set, it is plain text: `+` marks an added item, `~` a changed
    /// item, and changed words are `[-old-]` and `{+new+}`.
    ///
    /// The HTML class names and CSS custom properties are at
    /// https://openskopos.org/docs/render/
    Render {
        /// A JSON, YAML or Markdown file
        file: PathBuf,
        /// Write HTML: one self-contained page with the default stylesheet
        #[arg(long)]
        html: bool,
        /// HTML: leave out the default stylesheet
        #[arg(long, requires = "html")]
        no_style: bool,
        /// HTML: add the CSS of this file after the default stylesheet
        #[arg(long, value_name = "FILE", requires = "html")]
        css: Option<PathBuf>,
        /// HTML: write only the document element, to put in a page of your
        /// own, with no page and no stylesheet
        #[arg(long, requires = "html", conflicts_with_all = ["no_style", "css"])]
        fragment: bool,
        /// An earlier version of the document to compare with
        #[arg(long, value_name = "FILE")]
        previous: Option<PathBuf>,
        /// Text: the width of a line
        #[arg(long, default_value_t = 80, conflicts_with = "html")]
        width: usize,
        /// The file to write. Without it, the view goes to standard output.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

/// The HTML options of `skopos render`.
struct HtmlArgs {
    no_style: bool,
    css: Option<PathBuf>,
    fragment: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Target {
    Json,
    Yaml,
    #[value(alias = "md")]
    Markdown,
}

/// The format of a file.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FileFormat {
    Data(Format),
    Markdown,
}

#[derive(Clone, Copy, ValueEnum)]
enum ExportTool {
    #[value(name = "openspec")]
    OpenSpec,
    Kiro,
    #[value(name = "speckit")]
    SpecKit,
}

impl From<ExportTool> for Tool {
    fn from(t: ExportTool) -> Tool {
        match t {
            ExportTool::OpenSpec => Tool::OpenSpec,
            ExportTool::Kiro => Tool::Kiro,
            ExportTool::SpecKit => Tool::SpecKit,
        }
    }
}

/// Runs the tool with its arguments. The first argument is the name of the
/// program. The result is the exit code: 0 if all went well, 1 if a command
/// found a problem, and 2 if the arguments are wrong.
pub fn run<I, T>(args: I, host: &mut dyn Host) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        // Help, the version and wrong arguments.
        Err(e) => {
            let stream = if e.use_stderr() {
                Stream::Stderr
            } else {
                Stream::Stdout
            };
            let rendered = e.render();
            let text = if host.color(stream) {
                rendered.ansi().to_string()
            } else {
                rendered.to_string()
            };
            match stream {
                Stream::Stdout => {
                    emit(host, &text);
                }
                Stream::Stderr => host.stderr(&text),
            }
            return u8::try_from(e.exit_code()).unwrap_or(2);
        }
    };
    let mut cmd = Commands { host };
    let ok = match cli.command {
        Command::Check {
            files,
            json,
            fix,
            fmt,
            ids,
            conflicts,
            all,
        } => cmd.check(
            &files,
            CheckOptions {
                json,
                fix,
                fmt: fmt || all,
                ids: ids || all,
                conflicts: conflicts || all,
            },
        ),
        Command::Fmt { files, check } => cmd.fmt(&files, check),
        Command::Convert {
            file,
            to,
            output,
            inputs,
        } => cmd.convert(&file, to, output.as_deref(), &inputs),
        Command::Import {
            file,
            stored,
            output,
        } => cmd.import(&file, &stored, output.as_deref()),
        Command::Ids { files, check } => cmd.ids(&files, check),
        Command::Export {
            file,
            to,
            output,
            name,
            number,
            force,
            dry_run,
        } => cmd.export(
            &file,
            to.into(),
            &output,
            Options {
                name,
                number,
                existing: Vec::new(),
            },
            force,
            dry_run,
        ),
        Command::Diff { old, new, json } => cmd.diff(&old, &new, json),
        Command::History { files, since, json } => cmd.history(&files, since, json),
        Command::Trace {
            reference,
            files,
            json,
        } => cmd.trace(&reference, &files, json),
        Command::Merge {
            main,
            other,
            base,
            pairs,
            output,
            json,
        } => cmd.merge(
            &main,
            &other,
            base.as_deref(),
            &pairs,
            output.as_deref(),
            json,
        ),
        Command::Compact {
            files,
            context,
            out,
            archive,
            json,
        } => cmd.compact(&files, &context, out.as_deref(), archive.as_deref(), json),
        Command::Search { query, files, json } => cmd.search(&query, &files, json),
        Command::Conflicts { files, json } => cmd.conflicts(&files, json),
        Command::Resolve { file, id } => cmd.resolve(&file, &id),
        Command::Render {
            file,
            html,
            no_style,
            css,
            fragment,
            previous,
            width,
            output,
        } => cmd.render(
            &file,
            previous.as_deref(),
            html.then_some(HtmlArgs {
                no_style,
                css,
                fragment,
            }),
            width,
            output.as_deref(),
        ),
    };
    if ok {
        0
    } else {
        1
    }
}

/// The format of a file, from its name.
fn format_of(path: &Path) -> Result<FileFormat, Problem> {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("json") => Ok(FileFormat::Data(Format::Json)),
        Some("yaml") | Some("yml") => Ok(FileFormat::Data(Format::Yaml)),
        Some("md") | Some("markdown") => Ok(FileFormat::Markdown),
        _ => Err(Problem::new(
            "",
            "the file name must end with .json, .yaml, .yml or .md",
        )),
    }
}

/// The format of a JSON or YAML file, from its name.
fn data_format_of(path: &Path) -> Result<Format, Problem> {
    match format_of(path)? {
        FileFormat::Data(format) => Ok(format),
        FileFormat::Markdown => Err(Problem::new(
            "",
            "this command works on JSON and YAML files. To read Markdown, use skopos convert or skopos import",
        )),
    }
}

/// A Markdown error as a problem. The message starts with the line.
fn markdown_problem(e: &markdown::Error) -> Problem {
    let line = e.line.map(|l| format!("line {l}: ")).unwrap_or_default();
    match &e.problem {
        Some(p) => Problem {
            message: format!("{line}{}", p.message),
            ..p.clone()
        },
        None => Problem::new("", format!("{line}{}", e.message)),
    }
}

/// Writes text to standard output. If the reader closed the pipe, for example
/// `skopos convert ... | head`, the tool stops writing with no error.
fn emit(host: &mut dyn Host, text: &str) -> bool {
    match host.stdout(text) {
        Ok(()) => true,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => true,
        Err(e) => {
            host.stderr(&format!("cannot write to standard output: {e}\n"));
            false
        }
    }
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

/// The sequence number of a Spec Kit feature folder such as `004-billing`:
/// three or more digits and `-`. A folder with a timestamp prefix, such as
/// `20261110-093000-login`, has no sequence number. Spec Kit reads the
/// folders in the same way.
fn speckit_folder_number(folder: &str) -> Option<(u32, &str)> {
    let digits = folder.bytes().take_while(u8::is_ascii_digit).count();
    let rest = folder[digits..].strip_prefix('-')?;
    if digits < 3 {
        return None;
    }
    let time = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 8 && time == 6 && rest[time..].starts_with('-') {
        return None;
    }
    Some((folder[..digits].parse().ok()?, rest))
}

#[derive(Clone, Copy)]
struct CheckOptions {
    json: bool,
    fix: bool,
    fmt: bool,
    ids: bool,
    conflicts: bool,
}

#[derive(Serialize)]
struct FileProblems {
    file: String,
    /// With --fix: the fixes that the tool applied.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    fixed: Vec<Fix>,
    problems: Vec<Problem>,
}

#[derive(Serialize)]
struct FileConflicts {
    file: String,
    conflicts: Vec<merge::OpenConflict>,
}

/// True if a file name in a folder walk is an OpenSkopos data file
/// (`*.skopos.json`, `*.skopos.yaml`, or `*.skopos.yml`).
fn is_skopos_data_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".skopos.json")
        || lower.ends_with(".skopos.yaml")
        || lower.ends_with(".skopos.yml")
}

/// True if a file name in a folder walk is searchable by `skopos search`
/// (`*.skopos.json`, `*.skopos.yaml`, `*.skopos.yml`, or `*.skopos.jsonl.zst`).
fn is_skopos_searchable_file(name: &str) -> bool {
    is_skopos_data_file(name) || name.to_ascii_lowercase().ends_with(".skopos.jsonl.zst")
}

fn format_id_report(report: &skopos_core::IdReport) -> String {
    let mut changes: Vec<String> = Vec::new();
    if let Some(ref id) = report.artifact_id {
        changes.push(format!("/id gets {id}"));
    }
    for a in &report.participants {
        changes.push(format!("/participants/{} gets {}", a.index, a.id));
    }
    if report.participant_refs_changed && report.participants.is_empty() {
        changes.push("participant references updated".to_string());
    }
    for a in &report.assigned {
        changes.push(format!("/items/{} gets {}", a.index, a.id));
    }
    if report.counters_changed {
        changes.push("id_counters changes".to_string());
    }
    changes.join(", ")
}

/// Directories skipped during recursive folder walks.
fn skip_walk_dir(name: &str) -> bool {
    matches!(name, ".git" | "node_modules" | "target")
}

/// The commands, with the host that they use.
struct Commands<'h> {
    host: &'h mut dyn Host,
}

impl Commands<'_> {
    fn out(&mut self, text: &str) -> bool {
        emit(self.host, text)
    }

    /// Writes one line to standard error.
    fn err(&mut self, line: &str) {
        self.host.stderr(&format!("{line}\n"));
    }

    fn report(&mut self, path: &Path, problem: &Problem) {
        self.err(&format!("{}: {problem}", path.display()));
    }

    fn write_file(&mut self, path: &Path, text: &str) -> bool {
        match self.host.write(path, text) {
            Ok(()) => true,
            Err(e) => {
                self.err(&format!("{}: cannot write the file: {e}", path.display()));
                false
            }
        }
    }

    fn write_bytes_file(&mut self, path: &Path, bytes: &[u8]) -> bool {
        match self.host.write_bytes(path, bytes) {
            Ok(()) => true,
            Err(e) => {
                self.err(&format!("{}: cannot write the file: {e}", path.display()));
                false
            }
        }
    }

    fn read_text(&mut self, path: &Path) -> Result<String, Problem> {
        let cannot = |e: &dyn std::fmt::Display| format!("cannot read the file: {e}");
        let bytes = self
            .host
            .read(path)
            .map_err(|e| Problem::new("", cannot(&e)))?;
        String::from_utf8(bytes).map_err(|_| {
            let e = io::Error::new(
                io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            );
            Problem::new("", cannot(&e))
        })
    }

    /// Reads a JSON or YAML file into its format, its text and its value.
    fn read(&mut self, path: &Path) -> Result<(Format, String, Value), Problem> {
        let format = data_format_of(path)?;
        let text = self.read_text(path)?;
        let doc = parse(&text, format)?;
        Ok((format, text, doc))
    }

    /// Reads a JSON, YAML or Markdown file into a document. Warnings go to
    /// standard error.
    fn read_any(&mut self, path: &Path) -> Result<Value, Vec<Problem>> {
        self.read_any_with_format(path).map(|(doc, _)| doc)
    }

    /// [`Self::read_any`], with the format of the file. The reader of
    /// Markdown checks the document, so a Markdown document that it gives has
    /// no problems.
    fn read_any_with_format(&mut self, path: &Path) -> Result<(Value, FileFormat), Vec<Problem>> {
        match format_of(path).map_err(|p| vec![p])? {
            FileFormat::Data(format) => {
                let text = self.read_text(path).map_err(|p| vec![p])?;
                let doc = parse(&text, format).map_err(|p| vec![p])?;
                Ok((doc, FileFormat::Data(format)))
            }
            FileFormat::Markdown => {
                let text = self.read_text(path).map_err(|p| vec![p])?;
                let name = path.file_name().and_then(|n| n.to_str());
                let fill = self.host.fill();
                match markdown::read_with(&text, name, &fill) {
                    Ok((doc, warnings)) => {
                        for w in &warnings {
                            self.err(&format!("{}: warning: {w}", path.display()));
                        }
                        Ok((doc, FileFormat::Markdown))
                    }
                    Err(errors) => Err(errors.iter().map(markdown_problem).collect()),
                }
            }
        }
    }

    /// Reads a file, or reports its problems and gives `None`.
    fn read_or_report(&mut self, path: &Path) -> Option<Value> {
        match self.read_any(path) {
            Ok(doc) => Some(doc),
            Err(problems) => {
                for p in &problems {
                    self.report(path, p);
                }
                None
            }
        }
    }

    /// Reads a JSON, YAML or Markdown document and checks it. Reports each
    /// problem.
    fn read_valid(&mut self, path: &Path) -> Option<Value> {
        let doc = self.read_or_report(path)?;
        let problems = check(&doc);
        if problems.is_empty() {
            return Some(doc);
        }
        for p in &problems {
            self.report(path, p);
        }
        self.err(&format!(
            "{}: fix the {} first.",
            path.display(),
            plural(problems.len(), "problem")
        ));
        None
    }

    fn walk_dir_matching(
        &mut self,
        dir: &Path,
        matcher: fn(&str) -> bool,
        out: &mut Vec<PathBuf>,
    ) -> bool {
        let mut names = match self.host.read_dir(dir) {
            Ok(n) => n,
            Err(e) => {
                self.err(&format!("{}: cannot read the folder: {e}", dir.display()));
                return false;
            }
        };
        names.sort();
        for name in names {
            let full = dir.join(&name);
            if self.host.is_dir(&full) {
                if !skip_walk_dir(&name) && !self.walk_dir_matching(&full, matcher, out) {
                    return false;
                }
            } else if matcher(&name) {
                out.push(full);
            }
        }
        true
    }

    fn expand_paths(&mut self, inputs: &[PathBuf]) -> Result<Vec<PathBuf>, bool> {
        self.expand_paths_with(inputs, is_skopos_data_file)
    }

    fn expand_paths_with(
        &mut self,
        inputs: &[PathBuf],
        matcher: fn(&str) -> bool,
    ) -> Result<Vec<PathBuf>, bool> {
        let mut out = Vec::new();
        for path in inputs {
            // A folder whose name ends in `.json`, `.yaml`, `.yml`, or `.md`
            // (for example `folder.json/`) is treated as a file path so reading
            // it reports the expected "Is a directory" error instead of
            // silently expanding to zero files.
            if self.host.is_dir(path) && format_of(path).is_err() {
                let mut found = Vec::new();
                if !self.walk_dir_matching(path, matcher, &mut found) {
                    return Err(false);
                }
                found.sort();
                out.extend(found);
            } else {
                out.push(path.clone());
            }
        }
        Ok(out)
    }

    fn check(&mut self, inputs: &[PathBuf], opts: CheckOptions) -> bool {
        let Ok(files) = self.expand_paths(inputs) else {
            return false;
        };
        let mut results = Vec::with_capacity(files.len());
        for path in &files {
            let mut fixed = vec![];
            let mut problems = Vec::new();
            match format_of(path) {
                Err(p) => problems.push(p),
                Ok(FileFormat::Markdown) => match self.read_any_with_format(path) {
                    Ok((doc, _)) => {
                        if opts.conflicts {
                            for c in merge::conflicts(&doc) {
                                problems.push(
                                    Problem::rule("", "open-conflict", format!("open conflict: {c}"))
                                        .with_hint(
                                            "Accept one item of the pair with skopos resolve, or set status in the file.",
                                        ),
                                );
                            }
                        }
                    }
                    Err(errs) => problems.extend(errs),
                },
                Ok(FileFormat::Data(format)) => match self.read_text(path) {
                    Err(p) => problems.push(p),
                    Ok(raw_text) => match parse(&raw_text, format) {
                        Err(p) => problems.push(p),
                        Ok(mut doc) => {
                            let mut dirty = false;
                            let mut id_errors = Vec::new();
                            if opts.fix && opts.ids {
                                match assign_ids_with(&mut doc, &mut || {
                                    self.host.fill().artifact_id
                                }) {
                                    Ok(report) if report.changed() => {
                                        dirty = true;
                                        fixed.push(Fix {
                                            label: format_id_report(&report),
                                            patch: vec![],
                                        });
                                    }
                                    Ok(_) => {}
                                    Err(errs) => id_errors = errs,
                                }
                            }
                            if opts.fix {
                                let (new_doc, applied) = fix_all(&doc);
                                if !applied.is_empty() {
                                    doc = new_doc;
                                    dirty = true;
                                    fixed.extend(applied);
                                }
                            }
                            let canonical = write(&doc, format);
                            if opts.fix && opts.fmt && !dirty && canonical != raw_text {
                                dirty = true;
                                fixed.push(Fix {
                                    label: "Format in canonical layout".to_string(),
                                    patch: vec![],
                                });
                            }
                            if dirty && !self.write_file(path, &canonical) {
                                return false;
                            }
                            let doc_problems = check(&doc);
                            if doc_problems.is_empty() {
                                problems.extend(id_errors);
                            } else {
                                problems.extend(doc_problems);
                            }
                            if opts.ids && !opts.fix {
                                let mut probe = doc.clone();
                                match assign_ids_with(&mut probe, &mut || {
                                    "pa_0000000000000000".to_string()
                                }) {
                                    Ok(report) if report.changed() => {
                                        problems.push(
                                            Problem::rule(
                                                "",
                                                "ids",
                                                format!("needs IDs: {}", format_id_report(&report)),
                                            )
                                            .with_hint(
                                                "Run skopos ids (or skopos check --ids --fix) to assign IDs and resolve participant names.",
                                            ),
                                        );
                                    }
                                    Ok(_) => {}
                                    Err(_) => {
                                        // Missing item type is already reported by check(&doc).
                                    }
                                }
                            }
                            if opts.fmt && !dirty && canonical != raw_text {
                                problems.push(
                                    Problem::rule(
                                        "",
                                        "formatting",
                                        "not in canonical key order and layout",
                                    )
                                    .with_hint(
                                        "Run skopos fmt (or skopos check --fmt --fix) to format the file.",
                                    ),
                                );
                            }
                            if opts.conflicts {
                                for c in merge::conflicts(&doc) {
                                    problems.push(
                                        Problem::rule(
                                            "",
                                            "open-conflict",
                                            format!("open conflict: {c}"),
                                        )
                                        .with_hint(
                                            "Accept one item of the pair with skopos resolve, or set status in the file.",
                                        ),
                                    );
                                }
                            }
                        }
                    },
                },
            }
            results.push(FileProblems {
                file: path.display().to_string(),
                fixed,
                problems,
            });
        }
        let with_problems = results.iter().filter(|r| !r.problems.is_empty()).count();

        if opts.json {
            let mut text = serde_json::to_string_pretty(&results).expect("problems serialize");
            text.push('\n');
            self.out(&text);
        } else {
            let mut lines = String::new();
            for r in &results {
                for f in &r.fixed {
                    lines.push_str(&format!("{}: fixed: {}\n", r.file, f.label));
                }
                for p in &r.problems {
                    lines.push_str(&format!("{}: {p}\n", r.file));
                    // The hint, when it says more than the message.
                    if !p.hint.is_empty() && p.hint != Problem::new("", &p.message).hint {
                        lines.push_str(&format!("  {}\n", p.hint));
                    }
                }
            }
            self.out(&lines);
            let count: usize = results.iter().map(|r| r.problems.len()).sum();
            if count == 0 {
                self.err(&format!("{}: no problems.", plural(files.len(), "file")));
            } else {
                self.err(&format!(
                    "{} in {} of {}.",
                    plural(count, "problem"),
                    with_problems,
                    plural(files.len(), "file")
                ));
                let fixable = results
                    .iter()
                    .flat_map(|r| &r.problems)
                    .filter(|p| p.fix.is_some())
                    .count();
                if fixable > 0 {
                    self.err(&format!(
                        "{} can be fixed with skopos check --fix.",
                        if fixable == 1 {
                            "1 problem".to_string()
                        } else {
                            format!("{fixable} problems")
                        }
                    ));
                }
            }
        }
        with_problems == 0
    }

    fn fmt(&mut self, inputs: &[PathBuf], check_only: bool) -> bool {
        let Ok(files) = self.expand_paths(inputs) else {
            return false;
        };
        let mut ok = true;
        for path in &files {
            let (format, old_text, doc) = match self.read(path) {
                Ok(r) => r,
                Err(problem) => {
                    self.report(path, &problem);
                    ok = false;
                    continue;
                }
            };
            let text = write(&doc, format);
            if text == old_text {
                continue;
            }
            if check_only {
                self.out(&format!("{}\n", path.display()));
                ok = false;
            } else {
                ok &= self.write_file(path, &text);
            }
        }
        ok
    }

    fn convert(
        &mut self,
        file: &Path,
        to: Target,
        output: Option<&Path>,
        inputs: &[PathBuf],
    ) -> bool {
        let Some(doc) = self.read_or_report(file) else {
            return false;
        };
        let text = match to {
            Target::Json => write(&doc, Format::Json),
            Target::Yaml => write(&doc, Format::Yaml),
            Target::Markdown => {
                let mut others = Vec::with_capacity(inputs.len());
                for path in inputs {
                    others.push(match self.read_or_report(path) {
                        Some(doc) => doc,
                        None => return false,
                    });
                }
                markdown::write(&doc, &others)
            }
        };
        match output {
            Some(path) => self.write_file(path, &text),
            None => self.out(&text),
        }
    }

    fn import(&mut self, file: &Path, stored_path: &Path, output: Option<&Path>) -> bool {
        if format_of(file).ok() != Some(FileFormat::Markdown) {
            self.report(file, &Problem::new("", "the file name must end with .md"));
            return false;
        }
        let (stored_format, _, stored) = match self.read(stored_path) {
            Ok(r) => r,
            Err(problem) => {
                self.report(stored_path, &problem);
                return false;
            }
        };
        let format = match output.map(data_format_of) {
            Some(Ok(format)) => format,
            Some(Err(problem)) => {
                self.report(output.expect("given"), &problem);
                return false;
            }
            None => stored_format,
        };
        let Some(read_doc) = self.read_or_report(file) else {
            return false;
        };
        let now = self.host.fill().now;
        let doc = markdown::next_version_at(&stored, &read_doc, &now);
        let problems = check(&doc);
        if !problems.is_empty() {
            for p in &problems {
                self.report(file, p);
            }
            return false;
        }
        let version = |d: &Value| d.get("version").map(Value::to_string).unwrap_or_default();
        let stored_final = stored.get("status").and_then(Value::as_str) == Some("final");
        let what = if !stored_final {
            format!("the file replaces draft version {}", version(&doc))
        } else if doc == stored {
            format!(
                "no change: version {} is final and its content is the same",
                version(&stored)
            )
        } else {
            format!("new draft version {}", version(&doc))
        };
        self.err(&format!("{}: {what}", file.display()));
        let text = write(&doc, format);
        match output {
            Some(path) => self.write_file(path, &text),
            None => self.out(&text),
        }
    }

    fn ids(&mut self, inputs: &[PathBuf], check_only: bool) -> bool {
        let Ok(files) = self.expand_paths(inputs) else {
            return false;
        };
        let mut ok = true;
        for path in &files {
            let (format, _, mut doc) = match self.read(path) {
                Ok(r) => r,
                Err(problem) => {
                    self.report(path, &problem);
                    ok = false;
                    continue;
                }
            };
            let report_ids = match assign_ids_with(&mut doc, &mut || self.host.fill().artifact_id) {
                Ok(r) => r,
                Err(problems) => {
                    for p in &problems {
                        self.report(path, p);
                    }
                    ok = false;
                    continue;
                }
            };
            if !report_ids.changed() {
                continue;
            }
            self.out(&format!(
                "{}: {}\n",
                path.display(),
                format_id_report(&report_ids)
            ));
            if check_only {
                ok = false;
            } else {
                ok &= self.write_file(path, &write(&doc, format));
            }
        }
        ok
    }

    /// Every file under a folder, as paths from `root` with `/` between
    /// folders, in sorted order. A missing folder has no files.
    fn files_under(&mut self, root: &Path, folder: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![root.join(folder)];
        while let Some(dir) = stack.pop() {
            let Ok(names) = self.host.read_dir(&dir) else {
                continue;
            };
            for name in names {
                let path = dir.join(name);
                if self.host.is_dir(&path) {
                    stack.push(path);
                } else if let Ok(rel) = path.strip_prefix(root) {
                    let parts: Vec<String> = rel
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy().to_string())
                        .collect();
                    out.push(parts.join("/"));
                }
            }
        }
        out.sort();
        out
    }

    /// The paths of `Export::owned`, with each folder (a path that ends with
    /// `/`) replaced by the files under it.
    fn owned_files(&mut self, root: &Path, owned: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        for p in owned {
            match p.strip_suffix('/') {
                Some(folder) => out.extend(self.files_under(root, folder)),
                None => out.push(p.clone()),
            }
        }
        out
    }

    /// The OpenSpec files that an export reads: the main specs and the
    /// Markdown files of the open changes. Archived changes are not read.
    fn openspec_files(&mut self, root: &Path) -> Vec<export::File> {
        let specs = self
            .files_under(root, "openspec/specs")
            .into_iter()
            .filter(|p| p.ends_with("/spec.md"));
        let changes = self
            .files_under(root, "openspec/changes")
            .into_iter()
            .filter(|p| !p.starts_with("openspec/changes/archive/") && p.ends_with(".md"));
        let paths: Vec<String> = specs.chain(changes).collect();
        paths
            .into_iter()
            .filter_map(|path| {
                let bytes = self.host.read(&root.join(&path)).ok()?;
                let text = String::from_utf8(bytes).ok()?;
                Some(export::File { path, text })
            })
            .collect()
    }

    /// The Spec Kit feature number: the number of the folder `NNN-<name>` in
    /// `specs/` if there is one, or one more than the highest number there.
    fn speckit_number(&mut self, root: &Path, name: &str) -> u32 {
        let mut highest = 0;
        let Ok(folders) = self.host.read_dir(&root.join("specs")) else {
            return 1;
        };
        for folder in folders {
            let Some((n, rest)) = speckit_folder_number(&folder) else {
                continue;
            };
            if rest == name {
                return n;
            }
            highest = highest.max(n);
        }
        highest.saturating_add(1)
    }

    fn export(
        &mut self,
        file: &Path,
        tool: Tool,
        root: &Path,
        mut options: Options,
        force: bool,
        dry_run: bool,
    ) -> bool {
        let Some(doc) = self.read_valid(file) else {
            return false;
        };
        if tool == Tool::SpecKit && options.number.is_none() {
            options.number = Some(self.speckit_number(root, &export::name(&doc, &options)));
        }
        if tool == Tool::OpenSpec {
            options.existing = self.openspec_files(root);
        }
        let out = match export::export(&doc, tool, &options) {
            Ok(out) => out,
            Err(e) => {
                self.err(&format!("{}: {e}", file.display()));
                return false;
            }
        };

        // Files of an earlier export that this export does not write. They
        // contain old items, so they must go.
        let stale: Vec<PathBuf> = self
            .owned_files(root, &out.owned)
            .into_iter()
            .filter(|p| !out.files.iter().any(|f| f.path == *p))
            .map(|p| root.join(p))
            .filter(|p| self.host.exists(p))
            .collect();
        let existing: Vec<PathBuf> = out
            .files
            .iter()
            .map(|f| root.join(&f.path))
            .filter(|p| self.host.exists(p))
            .collect();
        if !force && !dry_run && (!existing.is_empty() || !stale.is_empty()) {
            for p in &existing {
                self.err(&format!(
                    "{}: the file exists. Use --force to write over it.",
                    p.display()
                ));
            }
            for p in &stale {
                self.err(&format!(
                    "{}: the file is left over from an earlier export. Use --force to remove it.",
                    p.display()
                ));
            }
            return false;
        }

        let mut ok = true;
        for f in &out.files {
            let path = root.join(&f.path);
            if dry_run {
                self.out(&format!("{}\n", path.display()));
                continue;
            }
            if let Some(parent) = path.parent() {
                if let Err(e) = self.host.create_dir_all(parent) {
                    self.err(&format!(
                        "{}: cannot make the folder: {e}",
                        parent.display()
                    ));
                    ok = false;
                    continue;
                }
            }
            if self.write_file(&path, &f.text) {
                self.out(&format!("{}\n", path.display()));
            } else {
                ok = false;
            }
        }
        for path in &stale {
            if dry_run {
                self.out(&format!("{} (remove)\n", path.display()));
                continue;
            }
            match self.host.remove_file(path) {
                Ok(()) => {
                    self.err(&format!(
                        "removed {}: this export has no content for it",
                        path.display()
                    ));
                    // Remove the folders that are now empty, up to the export
                    // folder. OpenSpec counts any file under specs/.
                    let top = root.join(&out.folder);
                    let mut dir = path.parent();
                    while let Some(d) = dir.filter(|d| *d != top && d.starts_with(&top)) {
                        if self.host.remove_dir(d).is_err() {
                            break;
                        }
                        dir = d.parent();
                    }
                }
                Err(e) => {
                    self.err(&format!("{}: cannot remove the file: {e}", path.display()));
                    ok = false;
                }
            }
        }
        for w in &out.warnings {
            self.err(&format!("warning: {w}"));
        }
        if !out.not_exported.is_empty() {
            self.err(&format!(
                "Not exported to {} ({}):",
                tool.display_name(),
                plural(out.not_exported.len(), "item")
            ));
            for n in &out.not_exported {
                self.err(&format!(
                    "  {} ({}): {}",
                    n.reference, n.item_type, n.reason
                ));
            }
        }
        if tool == Tool::SpecKit && !dry_run && ok {
            // Spec Kit finds the feature to work on in .specify/feature.json,
            // not in the folder name. The tool does not change that file.
            self.err(&format!(
                "To work on this feature with Spec Kit, set \"feature_directory\" to \"{}\" in .specify/feature.json, or set SPECIFY_FEATURE_DIRECTORY.",
                out.folder
            ));
        }
        ok
    }

    fn diff(&mut self, old: &Path, new: &Path, json: bool) -> bool {
        let (Some(a), Some(b)) = (self.read_valid(old), self.read_valid(new)) else {
            return false;
        };
        let d = diff::diff(&a, &b);
        if json {
            let mut text = serde_json::to_string_pretty(&d).expect("a diff serializes");
            text.push('\n');
            self.out(&text)
        } else {
            self.out(&d.to_text())
        }
    }

    /// Reads and checks each file. Reports the problems of every file.
    fn read_all_valid(&mut self, files: &[PathBuf]) -> Option<Vec<Value>> {
        let docs: Vec<Option<Value>> = files.iter().map(|p| self.read_valid(p)).collect();
        docs.into_iter().collect()
    }

    fn history(&mut self, files: &[PathBuf], since: Option<u64>, json: bool) -> bool {
        let Some(docs) = self.read_all_valid(files) else {
            return false;
        };
        let h = history::history(&docs);
        if json {
            let mut text = serde_json::to_string_pretty(&h).expect("a history serializes");
            text.push('\n');
            self.out(&text)
        } else {
            self.out(&h.to_text(since))
        }
    }

    fn trace(&mut self, reference: &str, files: &[PathBuf], json: bool) -> bool {
        let Some(docs) = self.read_all_valid(files) else {
            return false;
        };
        let h = history::history(&docs);
        let item = match h.find(reference) {
            Ok(item) => item,
            Err(e) => {
                self.err(&e);
                return false;
            }
        };
        if json {
            let mut text = serde_json::to_string_pretty(item).expect("an item serializes");
            text.push('\n');
            self.out(&text)
        } else {
            self.out(&h.trace_text(item))
        }
    }

    fn compact(
        &mut self,
        files: &[PathBuf],
        context: &[PathBuf],
        out: Option<&Path>,
        archive: Option<&Path>,
        json: bool,
    ) -> bool {
        let Some(docs) = self.read_all_valid(files) else {
            return false;
        };
        let Some(context_docs) = self.read_all_valid(context) else {
            return false;
        };
        let now = self.host.fill().now;
        let options = compact::Options {
            now: Some(now),
            context: &context_docs,
            titles: Default::default(),
        };
        let result = match compact::compact(&docs, &options, &mut || self.host.fill().artifact_id) {
            Ok(r) => r,
            Err(problem) => {
                self.err(&problem.to_string());
                return false;
            }
        };
        for d in &result.drafts {
            let problems = check(&d.doc);
            for p in &problems {
                self.err(&format!("{} draft: {p}", d.kind));
            }
            if !problems.is_empty() {
                return false;
            }
        }
        if let Some(dir) = out {
            if let Err(e) = self.host.create_dir_all(dir) {
                self.err(&format!("{}: cannot make the folder: {e}", dir.display()));
                return false;
            }
            for d in &result.drafts {
                let path = dir.join(format!("{}.skopos.json", d.kind));
                if !self.write_file(&path, &write(&d.doc, Format::Json)) {
                    return false;
                }
            }
        }
        let archive_path = archive.map(PathBuf::from).or_else(|| {
            out.filter(|_| !result.drafts.is_empty())
                .map(|dir| dir.join("archive.skopos.jsonl.zst"))
        });
        if let Some(path) = archive_path {
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                if let Err(e) = self.host.create_dir_all(parent) {
                    self.err(&format!(
                        "{}: cannot make the folder: {e}",
                        parent.display()
                    ));
                    return false;
                }
            }
            let bytes = match search::encode_archive(&docs) {
                Ok(b) => b,
                Err(e) => {
                    self.err(&format!("{}: {e}", path.display()));
                    return false;
                }
            };
            if !self.write_bytes_file(&path, &bytes) {
                return false;
            }
        }
        if json {
            let mut text = serde_json::to_string_pretty(&result).expect("a compaction serializes");
            text.push('\n');
            self.out(&text)
        } else {
            self.out(&result.to_text())
        }
    }

    fn search(&mut self, query: &str, inputs: &[PathBuf], json: bool) -> bool {
        let Ok(files) = self.expand_paths_with(inputs, is_skopos_searchable_file) else {
            return false;
        };
        // Two passes: the second reads again only the archived versions that
        // the states of the hits need.
        let mut acc = search::TwoPassSearch::new(query);
        // The archives to read again, as paths: their bytes are not kept.
        let mut archives: Vec<(bool, &Path)> = Vec::new();
        let mut ok = true;
        for path in &files {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase);
            match ext.as_deref() {
                Some("zst") => {
                    let bytes = match self.host.read(path) {
                        Ok(b) => b,
                        Err(e) => {
                            self.err(&format!("{}: cannot read the file: {e}", path.display()));
                            ok = false;
                            continue;
                        }
                    };
                    if let Err(e) = acc.add_archive(bytes.as_slice()) {
                        self.err(&format!("{}: {e}", path.display()));
                        ok = false;
                    }
                    archives.push((true, path));
                }
                Some("jsonl") | Some("ndjson") => {
                    let bytes = match self.host.read(path) {
                        Ok(b) => b,
                        Err(e) => {
                            self.err(&format!("{}: cannot read the file: {e}", path.display()));
                            ok = false;
                            continue;
                        }
                    };
                    if let Err(e) = acc.add_lines(io::BufReader::new(bytes.as_slice())) {
                        self.err(&format!("{}: {e}", path.display()));
                        ok = false;
                    }
                    archives.push((false, path));
                }
                _ => match self.read_any(path) {
                    Ok(doc) => {
                        if let Err(e) = acc.add_doc(&doc) {
                            self.err(&format!("{}: {e}", path.display()));
                            ok = false;
                        }
                    }
                    Err(problems) => {
                        for p in &problems {
                            self.report(path, p);
                        }
                        ok = false;
                    }
                },
            }
        }
        if !ok {
            return false;
        }
        let mut pass = acc.finish_scan();
        if pass.needs_archives() {
            for &(zst, path) in &archives {
                let bytes = match self.host.read(path) {
                    Ok(b) => b,
                    Err(e) => {
                        self.err(&format!("{}: cannot read the file: {e}", path.display()));
                        return false;
                    }
                };
                let read = if zst {
                    pass.add_archive(bytes.as_slice())
                } else {
                    pass.add_lines(bytes.as_slice())
                };
                if let Err(e) = read {
                    self.err(&format!("{}: {e}", path.display()));
                    return false;
                }
            }
        }
        let result = pass.finish();
        if json {
            let mut text = serde_json::to_string_pretty(&result).expect("search serializes");
            text.push('\n');
            self.out(&text)
        } else {
            self.out(&result.to_text())
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn merge(
        &mut self,
        main_path: &Path,
        other_path: &Path,
        base_path: Option<&Path>,
        pair_args: &[String],
        output: Option<&Path>,
        json: bool,
    ) -> bool {
        let mut pairs = Vec::new();
        for p in pair_args {
            match p.split_once('=') {
                Some((m, o)) if !m.is_empty() && !o.is_empty() => {
                    pairs.push((m.to_string(), o.to_string()))
                }
                _ => {
                    self.err(&format!("--pair {p}: write the pair as MAIN_ID=OTHER_ID"));
                    return false;
                }
            }
        }
        let Some((main, main_format)) = self.read_valid_with_format(main_path) else {
            return false;
        };
        let Some(other) = self.read_valid(other_path) else {
            return false;
        };
        let base = match base_path {
            Some(path) => match self.read_valid(path) {
                Some(doc) => Some(doc),
                None => return false,
            },
            None => None,
        };
        let format = match output.map(format_of) {
            Some(Ok(format)) => format,
            Some(Err(problem)) => {
                self.report(output.expect("given"), &problem);
                return false;
            }
            None => main_format,
        };
        let options = merge::Options {
            base: base.as_ref(),
            pairs: (!pairs.is_empty()).then_some(pairs),
            now: Some(self.host.fill().now),
        };
        let result = match merge::merge(&main, &other, &options) {
            Ok(r) => r,
            Err(problem) => {
                self.report(other_path, &problem);
                return false;
            }
        };
        let problems = check(&result.doc);
        if !problems.is_empty() {
            for p in &problems {
                self.err(&format!("merged document: {p}"));
            }
            return false;
        }
        if json {
            let mut text = serde_json::to_string_pretty(&result).expect("a merge serializes");
            text.push('\n');
            return match output {
                Some(path) => self.write_file(path, &text),
                None => self.out(&text),
            };
        }
        let text = match format {
            FileFormat::Data(f) => write(&result.doc, f),
            FileFormat::Markdown => markdown::write(&result.doc, &[]),
        };
        let ok = match output {
            Some(path) => self.write_file(path, &text),
            None => self.out(&text),
        };
        let summary = result.to_text();
        self.host.stderr(&summary);
        ok
    }

    /// [`Self::read_valid`], with the format of the file.
    fn read_valid_with_format(&mut self, path: &Path) -> Option<(Value, FileFormat)> {
        let format = format_of(path).ok();
        let doc = self.read_valid(path)?;
        Some((doc, format?))
    }

    fn conflicts(&mut self, inputs: &[PathBuf], json: bool) -> bool {
        let single_explicit =
            inputs.len() == 1 && (!self.host.is_dir(&inputs[0]) || format_of(&inputs[0]).is_ok());
        let Ok(files) = self.expand_paths(inputs) else {
            return false;
        };
        if single_explicit {
            let file = &files[0];
            let Some(doc) = self.read_valid(file) else {
                return false;
            };
            let open = merge::conflicts(&doc);
            if json {
                let mut text = serde_json::to_string_pretty(&open).expect("conflicts serialize");
                text.push('\n');
                self.out(&text);
            } else {
                let lines: String = open.iter().map(|c| format!("{c}\n")).collect();
                self.out(&lines);
                if open.is_empty() {
                    self.err(&format!("{}: no open conflicts.", file.display()));
                } else {
                    self.err(&format!(
                        "{}: {} open. Accept one item of each pair with skopos resolve, or set status in the file.",
                        file.display(),
                        plural(open.len(), "conflict")
                    ));
                }
            }
            return open.is_empty();
        }

        let mut ok = true;
        let mut results = Vec::with_capacity(files.len());
        let mut total_open = 0usize;
        for file in &files {
            let Some(doc) = self.read_valid(file) else {
                ok = false;
                continue;
            };
            let open = merge::conflicts(&doc);
            total_open += open.len();
            results.push(FileConflicts {
                file: file.display().to_string(),
                conflicts: open,
            });
        }
        if json {
            let mut text = serde_json::to_string_pretty(&results).expect("conflicts serialize");
            text.push('\n');
            self.out(&text);
        } else {
            let mut lines = String::new();
            for r in &results {
                for c in &r.conflicts {
                    lines.push_str(&format!("{}: {c}\n", r.file));
                }
            }
            self.out(&lines);
            if total_open == 0 && ok {
                self.err(&format!(
                    "{}: no open conflicts.",
                    plural(files.len(), "file")
                ));
            } else if total_open > 0 {
                let with_open = results.iter().filter(|r| !r.conflicts.is_empty()).count();
                self.err(&format!(
                    "{} open in {} of {}. Accept one item of each pair with skopos resolve, or set status in the file.",
                    plural(total_open, "conflict"),
                    with_open,
                    plural(files.len(), "file")
                ));
            }
        }
        ok && total_open == 0
    }

    fn resolve(&mut self, file: &Path, id: &str) -> bool {
        let (format, _, mut doc) = match self.read(file) {
            Ok(r) => r,
            Err(problem) => {
                self.report(file, &problem);
                return false;
            }
        };
        match merge::resolve(&mut doc, id) {
            Ok(r) => {
                self.err(&format!(
                    "{}: accepted {}, rejected {}",
                    file.display(),
                    r.accepted,
                    r.rejected
                ));
                self.write_file(file, &write(&doc, format))
            }
            Err(problem) => {
                self.report(file, &problem);
                false
            }
        }
    }

    fn render(
        &mut self,
        file: &Path,
        previous: Option<&Path>,
        html: Option<HtmlArgs>,
        width: usize,
        output: Option<&Path>,
    ) -> bool {
        let Some(doc) = self.read_or_report(file) else {
            return false;
        };
        let previous = match previous {
            Some(path) => match self.read_or_report(path) {
                Some(p) => Some(p),
                None => return false,
            },
            None => None,
        };
        let text = match html {
            Some(h) => {
                let css = match &h.css {
                    Some(path) => match self.read_text(path) {
                        Ok(t) => Some(t),
                        Err(p) => {
                            self.report(path, &p);
                            return false;
                        }
                    },
                    None => None,
                };
                render::html(
                    &doc,
                    &HtmlOptions {
                        previous: previous.as_ref(),
                        fragment: h.fragment,
                        style: !h.no_style,
                        css: css.as_deref(),
                    },
                )
            }
            None => render::terminal(
                &doc,
                &TerminalOptions {
                    previous: previous.as_ref(),
                    color: output.is_none() && self.host.color(Stream::Stdout),
                    width,
                },
            ),
        };
        match output {
            Some(path) => self.write_file(path, &text),
            None => self.out(&text),
        }
    }
}
