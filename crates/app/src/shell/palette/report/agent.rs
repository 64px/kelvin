use std::sync::mpsc::TryRecvError;

use crate::shell::State;
use crate::shell::agentbar::agents::Ask;
use crate::shell::agentbar::run::{Ended, Process, Said};
use crate::shell::agentbar::{Home, run_id};

pub const WAIT_SECONDS: f64 = 180.0;

pub struct Run {
    process: Process,
    pub name: String,
    pub started: f64,
    reply: String,
    final_seen: bool,
    reader_done: bool,
}

pub enum Done {
    Answer(String),
    Failed(String),
}

pub fn offered(s: &mut State, scan: bool) -> Option<String> {
    if !crate::ai_switch::on(s) {
        return None;
    }
    if scan && s.agent_bar.running.is_none() {
        s.agent_bar.scan();
    }
    let ready = s.agents.port.is_some() && s.agents.token.is_some() && s.agent_bar.running.is_none();
    let kelvin = s.agent_bar.home.get_or_insert_with(Home::of_this_computer).kelvin.is_some();
    s.agent_bar.agent().filter(|_| ready && kelvin).map(|agent| agent.name.clone())
}

pub fn start(s: &mut State, prompt: &str, board: bool) -> Result<Run, String> {
    let agent = s.agent_bar.agent().cloned().ok_or("No agent is set up in the agent bar.")?;
    let (Some(port), Some(token)) = (s.agents.port, s.agents.token.clone()) else {
        return Err("Kelvin is not listening for agents.".to_owned());
    };
    let home = s.agent_bar.home.get_or_insert_with(Home::of_this_computer);
    let kelvin = home.kelvin.clone().ok_or("The kelvin command is missing beside Kelvin.")?;
    let work = home.work.join("report");
    let run = run_id();
    if !board {
        s.agents.deny(&run, &[]);
    }
    let ask = Ask { prompt, session: None, kelvin: &kelvin, port, token: token.text(), run: &run, work: &work, read_only: true };
    let launch = agent.launch(&ask, std::env::vars().collect());
    let process = Process::start(&launch, &work, s.waker.clone()).map_err(|error| format!("{} did not start: {error}", agent.name))?;
    Ok(Run { process, name: agent.name, started: s.ui.now, reply: String::new(), final_seen: false, reader_done: false })
}

impl Run {
    pub fn poll(&mut self, now: f64) -> Option<Done> {
        loop {
            match self.process.said.try_recv() {
                Ok(Said::Reply(text)) => {
                    self.reply = text;
                    self.final_seen = true;
                }
                Ok(Said::Note(text)) if !self.final_seen => self.reply = text,
                Ok(_) => {}
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.reader_done = true;
                    break;
                }
            }
        }
        if now - self.started > WAIT_SECONDS {
            self.process.stop();
            return Some(Done::Failed(format!("{} did not answer in {} seconds", self.name, WAIT_SECONDS as u32)));
        }
        match self.process.ended() {
            Ended::Finished { last_error, .. } if self.reader_done => Some(if self.reply.trim().is_empty() {
                Done::Failed(last_error.unwrap_or_else(|| format!("{} stopped without an answer", self.name)))
            } else {
                Done::Answer(std::mem::take(&mut self.reply))
            }),
            _ => None,
        }
    }

    pub fn stop(&mut self) {
        self.process.stop();
    }
}
