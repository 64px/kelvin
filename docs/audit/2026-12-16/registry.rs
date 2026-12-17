use kelvin_ax::attach::tool_name;
use kelvin_ax::cli::{argparse::Command, tree};
use kelvin_engine::core::{COMMANDS, PROJECT_OPS, QUERIES, ROUTE_STEPS, VCS_COMMANDS, VCS_QUERIES};
use serde_json::json;
use std::collections::BTreeMap;

fn visit(node: &Command, prefix: &str, cli: &mut BTreeMap<String, Vec<&'static str>>) {
    let name = format!("{prefix} {}", node.name);
    let flags = node
        .arguments
        .iter()
        .filter(|arg| !arg.hidden)
        .flat_map(|arg| arg.names.clone())
        .collect();
    assert!(cli.insert(name.clone(), flags).is_none());
    for sub in &node.subcommands {
        visit(sub, &name, cli);
    }
}

fn main() {
    let mut cli = BTreeMap::new();
    for command in &tree().subcommands {
        visit(command, "kelvin", &mut cli);
    }
    let mut ops = BTreeMap::new();
    for (group, names) in [
        (
            "command",
            COMMANDS.iter().map(|op| op.name).collect::<Vec<_>>(),
        ),
        ("query", QUERIES.iter().map(|op| op.name).collect()),
        ("route", ROUTE_STEPS.iter().map(|op| op.name).collect()),
        ("project", PROJECT_OPS.iter().map(|op| op.name).collect()),
        ("git_write", VCS_COMMANDS.iter().map(|op| op.name).collect()),
        ("git_read", VCS_QUERIES.iter().map(|op| op.name).collect()),
    ] {
        for name in names {
            assert!(
                ops.insert(tool_name(name), (name, group)).is_none(),
                "{name}"
            );
        }
    }
    println!(
        "{}",
        json!({"cli":cli,"ops":ops,"docs":kelvin_ax::codemode::docs()})
    );
}
