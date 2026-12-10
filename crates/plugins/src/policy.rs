use std::path::{Component, Path};

use kelvin_engine::core::{ArgDef, COMMANDS, Diff, Effect, Engine, FileArg, QUERIES, ReadScope, VCS_COMMANDS, VCS_QUERIES};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Failure;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Permission {
    #[serde(rename = "board.read")]
    BoardRead,
    #[serde(rename = "board.write")]
    BoardWrite,
    #[serde(rename = "schematic.read")]
    SchematicRead,
    #[serde(rename = "schematic.write")]
    SchematicWrite,
    #[serde(rename = "project.write")]
    ProjectWrite,
    #[serde(rename = "files.read")]
    FilesRead,
    #[serde(rename = "files.write")]
    FilesWrite,
    #[serde(rename = "network")]
    Network,
    #[serde(rename = "programs.open")]
    ProgramsOpen,
}

impl Permission {
    pub fn name(self) -> &'static str {
        match self {
            Permission::BoardRead => "board.read",
            Permission::BoardWrite => "board.write",
            Permission::SchematicRead => "schematic.read",
            Permission::SchematicWrite => "schematic.write",
            Permission::ProjectWrite => "project.write",
            Permission::FilesRead => "files.read",
            Permission::FilesWrite => "files.write",
            Permission::Network => "network",
            Permission::ProgramsOpen => "programs.open",
        }
    }

    pub fn is_reach(self) -> bool {
        matches!(self, Permission::FilesRead | Permission::FilesWrite | Permission::Network | Permission::ProgramsOpen)
    }
}

const GATE: &str = include_str!("policy_gate.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Read,
    Design,
    #[default]
    Project,
    All,
}

impl Level {
    const EVERY: [Level; 4] = [Level::Read, Level::Design, Level::Project, Level::All];

    pub fn name(self) -> &'static str {
        match self {
            Level::Read => "read",
            Level::Design => "design",
            Level::Project => "project",
            Level::All => "all",
        }
    }

    pub fn parse(word: &str) -> Result<Level, String> {
        Level::EVERY.into_iter().find(|level| level.name() == word).ok_or_else(|| format!("{word:?} is not a level; the levels are read, design, project and all"))
    }

    pub fn permissions(self) -> Permissions {
        use Permission::{BoardRead, BoardWrite, FilesRead, FilesWrite, Network, ProgramsOpen, ProjectWrite, SchematicRead, SchematicWrite};
        let mut list = vec![BoardRead, SchematicRead, FilesRead];
        if self >= Level::Design {
            list.extend([BoardWrite, SchematicWrite]);
        }
        if self >= Level::Project {
            list.extend([ProjectWrite, FilesWrite]);
        }
        if self >= Level::All {
            list.extend([Network, ProgramsOpen]);
        }
        Permissions { list, level: Some(self) }
    }

    pub fn require(self, needed: Level, target: &str) -> Result<(), Failure> {
        if self >= needed {
            return Ok(());
        }
        let error = match needed {
            Level::Read => "needs level read",
            Level::Design => "needs level design",
            Level::Project => "needs level project",
            Level::All => "needs level all",
        };
        Err(Failure::new(
            error,
            target,
            format!("this session runs at level {}", self.name()),
            format!("ask the user to start the server with `kelvin mcp --level {}`; a project's .kelvin/agent-level can hold it lower", needed.name()),
        ))
    }
}

pub fn level_for(op: &Operation, args: &Value) -> Level {
    let row = GATE.lines().find(|line| line.split(" | ").next() == Some(op.name));
    let listed = row.and_then(|line| line.rsplit(" | ").next()).and_then(|word| Level::parse(word).ok());
    let level = listed.unwrap_or(if op.command { Level::Design } else { Level::Read });
    let touches_files = op.args.iter().any(|def| matches!(def.file, Some(FileArg::Reads | FileArg::Path)) && given(args, def).is_some()) || args["copy_models"] == Value::Bool(true);
    if touches_files { level.max(Level::Project) } else { level }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permissions {
    list: Vec<Permission>,
    level: Option<Level>,
}

impl Permissions {
    pub fn all() -> Permissions {
        use Permission::{BoardRead, BoardWrite, FilesRead, FilesWrite, Network, ProgramsOpen, ProjectWrite, SchematicRead, SchematicWrite};
        Permissions::of(&[BoardRead, BoardWrite, SchematicRead, SchematicWrite, ProjectWrite, FilesRead, FilesWrite, Network, ProgramsOpen])
    }

    pub fn of(list: &[Permission]) -> Permissions {
        Permissions { list: list.to_vec(), level: None }
    }

    pub fn level(&self) -> Option<Level> {
        self.level
    }

    pub fn within(&self, outer: &Permissions) -> Permissions {
        Permissions { list: self.list.iter().copied().filter(|permission| outer.has(*permission)).collect(), level: outer.level.or(self.level) }
    }

    pub fn has(&self, wanted: Permission) -> bool {
        use Permission::{BoardRead, BoardWrite, SchematicRead, SchematicWrite};
        self.list.contains(&wanted)
            || match wanted {
                BoardRead => self.list.contains(&BoardWrite),
                SchematicRead => self.list.contains(&SchematicWrite),
                _ => false,
            }
    }

    pub fn require(&self, wanted: Permission, target: &str) -> Result<(), Failure> {
        if self.has(wanted) { Ok(()) } else { Err(self.denied(target, wanted)) }
    }

    pub fn require_any_read(&self, target: &str) -> Result<(), Failure> {
        if self.has(Permission::SchematicRead) { Ok(()) } else { self.require(Permission::BoardRead, target) }
    }

    pub fn require_writes(&self, engine: &Engine, target: &str, diff: &Diff) -> Result<(), Failure> {
        let design = engine.design();
        let documents = design.documents();
        for change in diff.added.iter().chain(&diff.modified).chain(&diff.removed) {
            let doc = documents.iter().find(|doc| design.name(**doc) == change.document);
            let needed = match doc {
                Some(kelvin_engine::core::DocId::Board) if change.kind != "settings" => Permission::BoardWrite,
                Some(kelvin_engine::core::DocId::Screen(_)) if change.kind != "settings" => Permission::SchematicWrite,
                _ => Permission::ProjectWrite,
            };
            if !self.has(needed) {
                return Err(self.denied(target, needed));
            }
        }
        Ok(())
    }

    fn denied(&self, target: &str, needed: Permission) -> Failure {
        let by_level = self.level.and_then(|level| {
            let lowest = Level::EVERY.into_iter().find(|lowest| lowest.permissions().has(needed))?;
            level.require(lowest, target).err()
        });
        by_level.unwrap_or_else(|| {
            Failure::new(
                "permission denied",
                target,
                format!("the plugin does not have the permission {:?}", needed.name()),
                format!("add {:?} to permissions in kelvin-plugin.toml", needed.name()),
            )
        })
    }

    pub fn require_reads(&self, engine: &Engine, target: &str, diff: &Diff) -> Result<(), Failure> {
        let design = engine.design();
        let documents = design.documents();
        for change in diff.added.iter().chain(&diff.modified).chain(&diff.removed) {
            match documents.iter().find(|doc| design.name(**doc) == change.document) {
                Some(kelvin_engine::core::DocId::Board) => self.require(Permission::BoardRead, target)?,
                Some(kelvin_engine::core::DocId::Screen(_)) => self.require(Permission::SchematicRead, target)?,
                _ => {}
            }
        }
        Ok(())
    }
}

fn given<'a>(args: &'a Value, def: &ArgDef) -> Option<&'a Value> {
    args.get(def.name).filter(|value| match value {
        Value::Null => false,
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        _ => true,
    })
}

fn named(op: &Operation, args: &Value, role: FileArg) -> Option<&'static str> {
    op.args.iter().find(|def| def.file == Some(role) && given(args, def).is_some()).map(|def| def.name)
}

pub fn read_argument(op: &Operation, args: &Value) -> Option<&'static str> {
    named(op, args, FileArg::Reads)
}

pub fn wire_file_argument(op: &Operation, args: &Value) -> Option<&'static str> {
    named(op, args, FileArg::Path).or_else(|| read_argument(op, args))
}

pub(crate) fn worksheet_outside(op: &Operation, args: &Value) -> Option<&'static str> {
    let leaves = |name: &str| {
        if name.starts_with("kicad-embed://") {
            return false;
        }
        let relative = name.strip_prefix("${KIPRJMOD}/").unwrap_or(name);
        let inside = |part: Component| matches!(part, Component::Normal(_) | Component::CurDir);
        relative.contains(['$', '%', ':']) || relative.starts_with('\\') || relative.split(['/', '\\']).any(|part| part == "..") || !Path::new(relative).components().all(inside)
    };
    let worksheet = |def: &&ArgDef| def.file == Some(FileArg::Worksheet) && given(args, def).and_then(Value::as_str).is_some_and(leaves);
    op.args.iter().find(worksheet).map(|def| def.name)
}

pub fn file_arguments<'a>(command: &str, args: &'a Value) -> Vec<(&'static str, &'a Value)> {
    let Some(op) = operation(command) else { return Vec::new() };
    op.args.iter().filter(|def| def.file.is_some()).filter_map(|def| given(args, def).map(|value| (def.name, value))).collect()
}

pub fn refusal(effects: &[Effect], args: &[ArgDef]) -> Option<&'static str> {
    if effects.contains(&Effect::RunsSimulator) {
        return Some("it starts the simulator, a separate program");
    }
    if effects.contains(&Effect::RunsGit) {
        return Some("it runs Git on the project folder");
    }
    if effects.contains(&Effect::DownloadsPart) {
        return Some("it downloads a part from the network; use kelvin.parts.import");
    }
    if args.iter().any(|def| matches!(def.file, Some(FileArg::Path | FileArg::TextPath))) {
        return Some("it reads or writes a file, and scripts have no file system");
    }
    None
}

pub struct Operation {
    pub name: &'static str,
    pub command: bool,
    pub title: &'static str,
    pub description: &'static str,
    pub args: &'static [ArgDef],
    pub effects: &'static [Effect],
    pub scope: ReadScope,
}

impl Operation {
    pub fn refusal(&self) -> Option<&'static str> {
        refusal(self.effects, self.args)
    }

    pub fn also_reads(&self) -> Option<Permission> {
        (self.scope == ReadScope::Both).then_some(Permission::SchematicRead)
    }

    pub fn reads(&self) -> Option<Permission> {
        if self.effects.contains(&Effect::SearchesParts) {
            return Some(Permission::Network);
        }
        match self.scope {
            ReadScope::Board | ReadScope::Both => Some(Permission::BoardRead),
            ReadScope::Schematic => Some(Permission::SchematicRead),
            ReadScope::Any => None,
        }
    }
}

pub fn operations() -> impl Iterator<Item = Operation> {
    let commands = COMMANDS.iter().map(|def| Operation { name: def.name, command: true, title: def.title, description: def.description, args: def.args, effects: def.effects, scope: ReadScope::Any });
    let queries = QUERIES.iter().chain(VCS_QUERIES).map(|def| Operation { name: def.name, command: false, title: def.title, description: def.description, args: def.args, effects: def.effects, scope: def.scope });
    let vcs = VCS_COMMANDS.iter().map(|def| Operation { name: def.name, command: true, title: def.title, description: def.description, args: def.args, effects: &[Effect::RunsGit], scope: ReadScope::Any });
    commands.chain(queries).chain(vcs)
}

pub fn operation(name: &str) -> Option<Operation> {
    operations().find(|op| op.name == name)
}

pub fn similar(name: &str, limit: usize) -> Vec<&'static str> {
    let words: Vec<String> = name.split(['.', '_', ' ']).filter(|word| word.len() > 1).map(str::to_lowercase).collect();
    let mut scored: Vec<(usize, &'static str)> = operations()
        .filter(|op| op.refusal().is_none())
        .filter_map(|op| {
            let own = op.name.to_lowercase();
            let score = words.iter().filter(|word| own.contains(word.as_str())).map(|word| word.len()).sum::<usize>();
            (score > 2).then_some((score, op.name))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.len().cmp(&b.1.len())).then(a.1.cmp(b.1)));
    scored.into_iter().take(limit).map(|(_, name)| name).collect()
}
