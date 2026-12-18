use std::fmt;

use crate::core::SearchScope;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotesCmd {
    List,
    Show { id: String },
    Add { title: String, category: String, content: String },
    Delete { id: String },
    Dedupe,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CasesCmd {
    List,
    Show { id: String },
    Add {
        patient_name: String,
        age: String,
        gender: String,
        chief_complaint: String,
        simillimum: String,
        potency_schedule: String,
        status: String,
    },
    Delete { id: String },
    Backup { dest: String },
    Restore { src: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Help,
    Version,
    Status { json: bool },
    Doctor { json: bool },
    Remedy { name: Option<String>, full: bool, json: bool },
    Affliction { name: Option<String>, json: bool },
    Search { query: String, scope: SearchScope, limit: usize, json: bool },
    Repertorize {
        terms: Vec<String>,
        must: Vec<String>,
        exclude: Vec<String>,
        limit: usize,
        json: bool,
    },
    Organon { target: Option<String>, json: bool },
    Articles { target: Option<String>, json: bool },
    Principles { json: bool },
    Bibliography { json: bool },
    Disclaimer { json: bool },
    Notes { cmd: NotesCmd, json: bool },
    Cases { cmd: CasesCmd, json: bool },
    Gui,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    MissingOperand(String),
    InvalidFlag(String),
    UnknownCommand(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOperand(m) => write!(f, "Missing operand: {m}"),
            Self::InvalidFlag(fl) => write!(f, "Unknown or invalid flag: {fl}"),
            Self::UnknownCommand(c) => write!(f, "Unknown command '{c}'. Run `homeopathy --help`."),
        }
    }
}

fn clean_tok(raw: &str) -> Result<String, CliError> {
    let t = raw.trim();
    if t.is_empty() || t.contains(['\0', '\r', '\n']) {
        return Err(CliError::MissingOperand("empty or control-char argument".into()));
    }
    Ok(t.to_string())
}

fn next_val(args: &[String], idx: &mut usize, flag: &str) -> Result<String, CliError> {
    *idx += 1;
    let raw = args
        .get(*idx)
        .ok_or_else(|| CliError::MissingOperand(format!("{flag} <value>")))?;
    clean_tok(raw)
}

pub fn parse_args(args: &[String]) -> Result<Action, CliError> {
    if args.is_empty() {
        return Ok(Action::Help);
    }
    // Support leading --json or -h / -V before subcommand
    let mut global_json = false;
    let mut pos = 0usize;
    while pos < args.len() {
        match args[pos].as_str() {
            "--json" => {
                global_json = true;
                pos += 1;
            }
            "-h" | "--help" => return Ok(Action::Help),
            "-V" | "--version" => return Ok(Action::Version),
            _ => break,
        }
    }
    let Some(cmd) = args.get(pos) else {
        return Ok(Action::Help);
    };
    let rest = &args[pos + 1..];
    match cmd.to_ascii_lowercase().as_str() {
        "help" => Ok(Action::Help),
        "version" => Ok(Action::Version),
        "status" => Ok(Action::Status { json: global_json || has_only_json(rest)? }),
        "doctor" => Ok(Action::Doctor { json: global_json || has_only_json(rest)? }),
        "principles" => Ok(Action::Principles { json: global_json || has_only_json(rest)? }),
        "bibliography" => Ok(Action::Bibliography { json: global_json || has_only_json(rest)? }),
        "disclaimer" => Ok(Action::Disclaimer { json: global_json || has_only_json(rest)? }),
        "remedy" => parse_remedy(rest, global_json),
        "affliction" => parse_optional_target(rest, global_json).map(|(name, json)| Action::Affliction { name, json }),
        "organon" => parse_optional_target(rest, global_json).map(|(target, json)| Action::Organon { target, json }),
        "articles" | "article" => parse_optional_target(rest, global_json).map(|(target, json)| Action::Articles { target, json }),
        "search" => parse_search(rest, global_json),
        "repertorize" | "rep" => parse_repertorize(rest, global_json),
        "notes" => parse_notes(rest, global_json),
        "cases" | "case" => parse_cases(rest, global_json),
        "gui" => Ok(Action::Gui),
        other => Err(CliError::UnknownCommand(other.into())),
    }
}

fn has_only_json(args: &[String]) -> Result<bool, CliError> {
    let mut json = false;
    for a in args {
        if a == "--json" {
            json = true;
        } else {
            return Err(CliError::InvalidFlag(a.into()));
        }
    }
    Ok(json)
}

fn parse_remedy(args: &[String], global_json: bool) -> Result<Action, CliError> {
    let mut json = global_json;
    let mut full = false;
    let mut parts = Vec::new();
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            "--full" => full = true,
            s if s.starts_with('-') => return Err(CliError::InvalidFlag(s.into())),
            s => parts.push(clean_tok(s)?),
        }
    }
    let name = if parts.is_empty() { None } else { Some(parts.join(" ")) };
    Ok(Action::Remedy { name, full, json })
}

fn parse_optional_target(args: &[String], global_json: bool) -> Result<(Option<String>, bool), CliError> {
    let mut json = global_json;
    let mut parts = Vec::new();
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            s if s.starts_with('-') => return Err(CliError::InvalidFlag(s.into())),
            s => parts.push(clean_tok(s)?),
        }
    }
    let target = if parts.is_empty() { None } else { Some(parts.join(" ")) };
    Ok((target, json))
}

fn parse_search(args: &[String], global_json: bool) -> Result<Action, CliError> {
    let mut json = global_json;
    let mut limit = 20usize;
    let mut scope = SearchScope::All;
    let mut query_parts = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "-l" | "--limit" => {
                let v = next_val(args, &mut i, "--limit")?;
                limit = v.parse().map_err(|_| CliError::InvalidFlag(format!("invalid limit '{v}'")))?;
                limit = limit.clamp(1, 200);
            }
            "--scope" => {
                let v = next_val(args, &mut i, "--scope")?;
                scope = SearchScope::parse(&v)
                    .ok_or_else(|| CliError::InvalidFlag(format!("invalid scope '{v}'")))?;
            }
            s if s.starts_with('-') => return Err(CliError::InvalidFlag(s.into())),
            s => query_parts.push(clean_tok(s)?),
        }
        i += 1;
    }
    if query_parts.is_empty() {
        return Err(CliError::MissingOperand("search <QUERY>".into()));
    }
    Ok(Action::Search {
        query: query_parts.join(" "),
        scope,
        limit,
        json,
    })
}

fn parse_repertorize(args: &[String], global_json: bool) -> Result<Action, CliError> {
    let mut json = global_json;
    let mut limit = 15usize;
    let mut terms = Vec::new();
    let mut must = Vec::new();
    let mut exclude = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "-l" | "--limit" => {
                let v = next_val(args, &mut i, "--limit")?;
                limit = v.parse().map_err(|_| CliError::InvalidFlag(format!("invalid limit '{v}'")))?;
                limit = limit.clamp(1, 100);
            }
            "--must" => {
                let v = next_val(args, &mut i, "--must")?;
                must.extend(v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
            }
            "--exclude" => {
                let v = next_val(args, &mut i, "--exclude")?;
                exclude.extend(v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
            }
            s if s.starts_with('-') => return Err(CliError::InvalidFlag(s.into())),
            s => terms.push(clean_tok(s)?),
        }
        i += 1;
    }
    if terms.is_empty() {
        return Err(CliError::MissingOperand("repertorize <SYMPTOMS...>".into()));
    }
    Ok(Action::Repertorize {
        terms,
        must,
        exclude,
        limit,
        json,
    })
}

fn parse_notes(args: &[String], global_json: bool) -> Result<Action, CliError> {
    let mut json = global_json;
    let mut filtered = Vec::new();
    for a in args {
        if a == "--json" {
            json = true;
        } else {
            filtered.push(a.clone());
        }
    }
    let Some(sub) = filtered.first() else {
        return Ok(Action::Notes { cmd: NotesCmd::List, json });
    };
    let rest = &filtered[1..];
    match sub.to_ascii_lowercase().as_str() {
        "list" => Ok(Action::Notes { cmd: NotesCmd::List, json }),
        "dedupe" => Ok(Action::Notes { cmd: NotesCmd::Dedupe, json }),
        "show" => {
            let id = rest.first().ok_or_else(|| CliError::MissingOperand("notes show <ID>".into()))?;
            Ok(Action::Notes { cmd: NotesCmd::Show { id: clean_tok(id)? }, json })
        }
        "delete" | "rm" => {
            let id = rest.first().ok_or_else(|| CliError::MissingOperand("notes delete <ID>".into()))?;
            Ok(Action::Notes { cmd: NotesCmd::Delete { id: clean_tok(id)? }, json })
        }
        "add" => {
            let mut title = "Clinical Consultation".to_string();
            let mut category = "General".to_string();
            let mut content_parts = Vec::new();
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "-t" | "--title" => title = next_val(rest, &mut i, "--title")?,
                    "-c" | "--category" => category = next_val(rest, &mut i, "--category")?,
                    s if s.starts_with('-') => return Err(CliError::InvalidFlag(s.into())),
                    s => content_parts.push(clean_tok(s)?),
                }
                i += 1;
            }
            if content_parts.is_empty() {
                return Err(CliError::MissingOperand("notes add <CONTENT>".into()));
            }
            Ok(Action::Notes {
                cmd: NotesCmd::Add {
                    title,
                    category,
                    content: content_parts.join(" "),
                },
                json,
            })
        }
        other => Err(CliError::UnknownCommand(format!("notes {other}"))),
    }
}

fn parse_cases(args: &[String], global_json: bool) -> Result<Action, CliError> {
    let mut json = global_json;
    let mut filtered = Vec::new();
    for a in args {
        if a == "--json" {
            json = true;
        } else {
            filtered.push(a.clone());
        }
    }
    let Some(sub) = filtered.first() else {
        return Ok(Action::Cases { cmd: CasesCmd::List, json });
    };
    let rest = &filtered[1..];
    match sub.to_ascii_lowercase().as_str() {
        "list" => Ok(Action::Cases { cmd: CasesCmd::List, json }),
        "show" => {
            let id = rest.first().ok_or_else(|| CliError::MissingOperand("cases show <ID>".into()))?;
            Ok(Action::Cases { cmd: CasesCmd::Show { id: clean_tok(id)? }, json })
        }
        "delete" | "rm" => {
            let id = rest.first().ok_or_else(|| CliError::MissingOperand("cases delete <ID>".into()))?;
            Ok(Action::Cases { cmd: CasesCmd::Delete { id: clean_tok(id)? }, json })
        }
        "backup" => {
            let dest = rest.first().ok_or_else(|| CliError::MissingOperand("cases backup <DEST_JSON>".into()))?;
            Ok(Action::Cases { cmd: CasesCmd::Backup { dest: clean_tok(dest)? }, json })
        }
        "restore" => {
            let src = rest.first().ok_or_else(|| CliError::MissingOperand("cases restore <SRC_JSON>".into()))?;
            Ok(Action::Cases { cmd: CasesCmd::Restore { src: clean_tok(src)? }, json })
        }
        "add" => {
            let mut patient_name = String::new();
            let mut age = String::new();
            let mut gender = String::new();
            let mut chief_complaint = String::new();
            let mut simillimum = String::new();
            let mut potency_schedule = "30C".to_string();
            let mut status = "Active - Evaluation".to_string();
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--name" => patient_name = next_val(rest, &mut i, "--name")?,
                    "--age" => age = next_val(rest, &mut i, "--age")?,
                    "--gender" => gender = next_val(rest, &mut i, "--gender")?,
                    "--complaint" => chief_complaint = next_val(rest, &mut i, "--complaint")?,
                    "--remedy" => simillimum = next_val(rest, &mut i, "--remedy")?,
                    "--potency" => potency_schedule = next_val(rest, &mut i, "--potency")?,
                    "--status" => status = next_val(rest, &mut i, "--status")?,
                    s if s.starts_with('-') => return Err(CliError::InvalidFlag(s.into())),
                    s if patient_name.is_empty() => patient_name = clean_tok(s)?,
                    s => return Err(CliError::InvalidFlag(format!("unexpected positional arg '{s}'"))),
                }
                i += 1;
            }
            if patient_name.is_empty() {
                return Err(CliError::MissingOperand("cases add --name <PATIENT>".into()));
            }
            Ok(Action::Cases {
                cmd: CasesCmd::Add {
                    patient_name,
                    age,
                    gender,
                    chief_complaint,
                    simillimum,
                    potency_schedule,
                    status,
                },
                json,
            })
        }
        other => Err(CliError::UnknownCommand(format!("cases {other}"))),
    }
}
