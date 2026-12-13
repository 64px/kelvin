use kelvin_ax::ax::{Client, Link, Machine};

use super::agents::Progress;
use super::{Agents, ConnectAgents};
use crate::shell::State;

const KELVIN: &str = "/opt/kelvin/kelvin";

fn open() -> State {
    let mut s = State::blank();
    s.connect_agents = Some(Box::new(ConnectAgents { agents: Agents::default() }));
    s
}

fn agents(s: &State) -> &Agents {
    &s.connect_agents.as_ref().expect("open").agents
}

fn with_agents(s: &mut State, name: &str) -> Machine {
    let machine = Machine::at(&crate::test_ref::scratch(name));
    for client in [Client::Cursor, Client::Zed] {
        let config = client.config(&machine);
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    }
    s.connect_agents.as_mut().unwrap().agents = Agents::of(machine.clone(), Some(KELVIN.to_owned()));
    machine
}

#[test]
fn found_agents_are_ticked_and_only_connect_writes_them() {
    let mut s = open();
    let machine = with_agents(&mut s, "agents-home");
    assert_eq!(agents(&s).ticked(), 2);
    assert_eq!(agents(&s).found().count(), 2);
    assert_eq!(agents(&s).missing().count(), Client::ALL.len() - 2);
    assert!(!Client::Cursor.config(&machine).exists(), "opening Connect writes nothing");
    s.connect_agent_tick(Client::Zed);
    s.connect_agent_connect();
    assert_eq!(Client::Cursor.entry_link(&machine, KELVIN), Link::Connected);
    assert!(!Client::Zed.config(&machine).exists(), "an unticked agent is left alone");
    assert!(s.connect_agents.is_none(), "a finished connect closes the dialog");
}

#[test]
fn a_different_entry_waits_for_replace_and_a_failure_keeps_the_dialog() {
    let mut s = open();
    let machine = Machine::at(&crate::test_ref::scratch("replace-home"));
    let theirs = "{\"mcpServers\":{\"kelvin\":{\"command\":\"/theirs\",\"args\":[\"mcp\"]}}}";
    let broken = "not json";
    for (client, text) in [(Client::Cursor, theirs), (Client::Windsurf, broken)] {
        let config = client.config(&machine);
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        std::fs::write(config, text).unwrap();
    }
    s.connect_agents.as_mut().unwrap().agents = Agents::of(machine.clone(), Some(KELVIN.to_owned()));
    assert_eq!(agents(&s).ticked(), 1, "the different entry is not ticked");
    s.connect_agent_connect();
    assert!(s.connect_agents.is_some(), "a failure is shown before the dialog closes");
    assert!(agents(&s).rows.iter().any(|row| row.seen.client == Client::Windsurf && matches!(row.progress, Progress::Failed(_))));
    assert_eq!(std::fs::read_to_string(Client::Cursor.config(&machine)).unwrap(), theirs);
    assert_eq!(std::fs::read_to_string(Client::Windsurf.config(&machine)).unwrap(), broken);
    s.connect_agent_replace(Client::Cursor);
    assert_eq!(Client::Cursor.entry_link(&machine, KELVIN), Link::Connected);
    assert!(agents(&s).rows.iter().any(|row| row.seen.client == Client::Cursor && row.progress == Progress::Connected));
}
