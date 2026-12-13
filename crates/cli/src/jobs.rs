use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use kelvin_ax::do_keys::kept_id;
use kelvin_engine::core::job::Job;
use serde_json::{Value, json};

use crate::mcp::ToolOutput;

const KEPT: usize = 8;
const KEPT_AFTER: Duration = Duration::from_secs(3);
const REPLY_BYTES: usize = 16 * 1024;
const STOP_PATIENCE: Duration = Duration::from_secs(10);
const WAIT_SECONDS: u64 = 45;

pub(crate) fn wait_of(arguments: &Value) -> Duration {
    Duration::from_secs(arguments["wait"].as_u64().unwrap_or(WAIT_SECONDS).clamp(1, 300))
}

struct Finished {
    id: String,
    state: &'static str,
    reply: Result<ToolOutput, String>,
}

#[derive(Default)]
pub(crate) struct Jobs {
    last: u64,
    finished: VecDeque<Finished>,
}

pub(crate) struct Running {
    id: String,
    started: Instant,
    job: Arc<Job>,
    waiters: Vec<(Value, Instant)>,
}

fn ended(job: &Job, cancelled: bool) -> &'static str {
    if cancelled {
        "cancelled"
    } else if job.stopped_because().is_some() {
        "stopped"
    } else {
        "done"
    }
}

fn kept_reply(reply: Result<ToolOutput, String>) -> Result<ToolOutput, String> {
    let cut = |mut text: String| {
        if text.len() > REPLY_BYTES {
            text.truncate(text.floor_char_boundary(REPLY_BYTES));
            text.push_str("\n(cut; ask again with a narrower call)");
        }
        text
    };
    reply.map(|out| ToolOutput { text: cut(out.text), png_base64: out.png_base64 }).map_err(cut)
}

impl Jobs {
    fn next_id(&mut self) -> String {
        self.last += 1;
        format!("j{}", self.last)
    }

    fn keep(&mut self, finished: Finished) {
        if self.finished.len() == KEPT {
            self.finished.pop_front();
        }
        self.finished.push_back(finished);
    }

    pub(crate) fn detach(&mut self, started: Instant, job: Arc<Job>) -> Running {
        Running { id: self.next_id(), started, job, waiters: Vec::new() }
    }

    pub(crate) fn file(&mut self, running: Running, reply: Result<ToolOutput, String>) -> Vec<(Value, Result<ToolOutput, String>)> {
        let state = ended(&running.job, false);
        self.keep(Finished { id: running.id.clone(), state, reply: kept_reply(reply) });
        running.waiters.into_iter().map(|(request, _)| (request, self.answer(&running.id))).collect()
    }

    pub(crate) fn notable(&mut self, started: Instant, job: &Job, cancelled: bool, reply: Result<ToolOutput, String>) -> Result<ToolOutput, String> {
        let state = ended(job, cancelled);
        if state == "done" && started.elapsed() < KEPT_AFTER {
            return reply;
        }
        let id = self.next_id();
        let line = format!("job: {id}\n");
        self.keep(Finished { id, state, reply: kept_reply(reply.clone()) });
        reply.map(|out| ToolOutput { text: format!("{line}{}", out.text), png_base64: out.png_base64 }).map_err(|text| format!("{line}{text}"))
    }

    pub(crate) fn answer(&self, id: &str) -> Result<ToolOutput, String> {
        let Some(finished) = self.finished.iter().find(|finished| finished.id == id) else {
            let held: Vec<&str> = self.finished.iter().map(|finished| finished.id.as_str()).collect();
            return Err(format!("no job {id}; {}", if held.is_empty() { "no job is held".to_owned() } else { format!("the jobs held are {}", held.join(", ")) }));
        };
        let head = format!("job: {id}\nstate: {}\n", finished.state);
        match &finished.reply {
            Ok(out) => Ok(ToolOutput { text: format!("{head}{}", out.text), png_base64: out.png_base64.clone() }),
            Err(text) => Err(format!("{head}{text}")),
        }
    }
}

impl Running {
    fn phase(&self) -> String {
        let (done, total) = self.job.progress();
        if total > 0 { format!("{} {done} of {total}", self.job.label()) } else { "working".to_owned() }
    }

    pub(crate) fn status(&self) -> ToolOutput {
        let id = &self.id;
        let checkpoint = self.job.latest().map_or_else(String::new, |snapshot| {
            let state = if snapshot.unfilled { "preview, zones not filled" } else { "checked" };
            format!(
                "checkpoint: {} routed, {} vias, {} ms, {state}\n",
                snapshot.routed, snapshot.vias, snapshot.elapsed_ms
            )
        });
        ToolOutput {
            text: format!(
                "job: {id}\nstate: running\nphase: {}\nelapsed: {} s\n{checkpoint}design: busy until it ends; nothing else can be read or changed meanwhile\nnext: do {{job: \"{id}\", wait: 120}} waits; do {{job: \"{id}\", stop: true}} stops it and keeps what is checked",
                self.phase(),
                self.started.elapsed().as_secs()
            ),
            png_base64: Vec::new(),
        }
    }

    fn busy(&self) -> String {
        let id = &self.id;
        format!("the design is busy with job {id} ({}); do {{job: \"{id}\", wait: 60}} to wait, or {{job: \"{id}\", stop: true}}", self.phase())
    }

    pub(crate) fn take_call(&mut self, jobs: &Jobs, request: Value, name: &str, arguments: &Value) -> Option<(Value, Result<ToolOutput, String>)> {
        let wanted = (name == "do").then(|| arguments["job"].as_str()).flatten();
        let Some(wanted) = wanted else { return Some((request, Err(self.busy()))) };
        if wanted != self.id {
            if kept_id(wanted) {
                let id = &self.id;
                return Some((request, Err(format!("the design is busy with job {id} ({}); do {{job: \"{id}\"}} waits for it, then do {{job: \"{wanted}\", from: n}} reads the kept result", self.phase()))));
            }
            return Some((request, jobs.answer(wanted)));
        }
        let patience = if arguments["stop"] == json!(true) {
            if arguments["discard"] == json!(true) {
                self.job.discard();
            } else {
                self.job.cancel();
            }
            STOP_PATIENCE
        } else {
            wait_of(arguments)
        };
        self.waiters.push((request, Instant::now() + patience));
        None
    }

    pub(crate) fn overdue(&mut self) -> Vec<(Value, Result<ToolOutput, String>)> {
        let now = Instant::now();
        let (overdue, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.waiters).into_iter().partition(|(_, deadline)| *deadline <= now);
        self.waiters = waiting;
        overdue.into_iter().map(|(request, _)| (request, Ok(self.status()))).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, PipeWriter, Write};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};

    use crate::mcp::{Hints, Recover, Tool, ToolOutput, serve};

    #[derive(Clone, Default)]
    struct Written(Arc<Mutex<Vec<u8>>>);

    impl Write for Written {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    struct Client {
        input: PipeWriter,
        output: Written,
        last: u64,
    }

    impl Client {
        fn send(&mut self, method: &str, params: Value) -> u64 {
            self.last += 1;
            writeln!(self.input, "{}", json!({ "jsonrpc": "2.0", "id": self.last, "method": method, "params": params })).unwrap();
            self.last
        }

        fn reply(&self, id: u64) -> Value {
            let deadline = Instant::now() + Duration::from_secs(120);
            loop {
                let text = String::from_utf8(self.output.0.lock().unwrap().clone()).unwrap();
                if let Some(reply) = text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()).find(|reply| reply["id"] == id) {
                    return reply;
                }
                assert!(Instant::now() < deadline, "no reply to {id}: {text}");
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        fn call(&mut self, name: &str, arguments: Value) -> (String, bool) {
            let id = self.send("tools/call", json!({ "name": name, "arguments": arguments }));
            let reply = self.reply(id);
            (reply["result"]["content"][0]["text"].as_str().unwrap_or_default().to_owned(), reply["result"]["isError"] == true)
        }
    }

    fn against<S: Recover + Send>(session: &mut S, tools: &[Tool<S>], script: impl FnOnce(&mut Client)) {
        let (reader, input) = std::io::pipe().unwrap();
        let output = Written::default();
        let written = output.clone();
        std::thread::scope(|scope| {
            scope.spawn(move || serve(session, tools, "", BufReader::new(reader), written).unwrap());
            let mut client = Client { input, output, last: 0 };
            script(&mut client);
        });
    }

    struct Held {
        release: std::sync::mpsc::Receiver<()>,
    }

    impl Recover for Held {
        fn recover(&mut self) {}
    }

    fn held(session: &mut Held, _: &str, arguments: Value) -> Result<ToolOutput, String> {
        if arguments["block"] == true {
            session.release.recv_timeout(Duration::from_secs(60)).map_err(|error| error.to_string())?;
        }
        Ok(ToolOutput { text: "answer: 42".to_owned(), png_base64: Vec::new() })
    }

    fn held_tools() -> [Tool<Held>; 2] {
        ["do", "search"].map(|name| Tool { name: name.to_owned(), title: "", description: String::new(), input_schema: json!({ "type": "object" }), hints: Hints::unspecified(), call: held })
    }

    #[test]
    fn a_call_that_outlasts_wait_returns_a_job_and_the_next_poll_gets_the_reply() {
        let (release, released) = std::sync::mpsc::channel();
        against(&mut Held { release: released }, &held_tools(), |client| {
            let (early, failed) = client.call("do", json!({ "block": true, "wait": 1 }));
            assert!(!failed && early.starts_with("job: j1\nstate: running\n"), "{early}");
            let (busy, failed) = client.call("search", json!({}));
            assert!(failed && busy.starts_with("the design is busy with job j1"), "{busy}");
            let ping = client.send("ping", json!({}));
            assert_eq!(client.reply(ping)["result"], json!({}));
            let listed = client.send("tools/list", json!({}));
            assert_eq!(client.reply(listed)["result"]["tools"].as_array().map(Vec::len), Some(2));
            let (still, _) = client.call("do", json!({ "job": "j1", "wait": 1 }));
            assert!(still.contains("state: running"), "{still}");
            release.send(()).unwrap();
            let (done, failed) = client.call("do", json!({ "job": "j1", "wait": 30 }));
            assert!(!failed && done == "job: j1\nstate: done\nanswer: 42", "{done}");
            assert_eq!(client.call("do", json!({ "job": "j1" })).0, done, "the reply is kept");
        });
    }

    #[test]
    fn a_quick_call_has_no_job_line() {
        let (_release, released) = std::sync::mpsc::channel();
        against(&mut Held { release: released }, &held_tools(), |client| {
            assert_eq!(client.call("do", json!({})), ("answer: 42".to_owned(), false));
            let (unknown, failed) = client.call("do", json!({ "job": "j1" }));
            assert!(failed && unknown == "no job j1; no job is held", "{unknown}");
        });
    }

    fn crossed_board(name: &str, nets: usize) -> PathBuf {
        let dir = crate::replay::scratch(name);
        let pad = |x: f64, y: f64, net: usize, side: usize| {
            format!("(footprint \"P\" (layer \"F.Cu\") (uuid \"cccccccc-{side:04}-4000-8000-{net:012}\") (at {x} {y}) (pad \"1\" smd circle (at 0 0) (size 0.8 0.8) (layers \"F.Cu\") (net \"N{net}\") (uuid \"dddddddd-{side:04}-4000-8000-{net:012}\")))\n")
        };
        let pads: String = (0..nets).map(|net| pad(100.0 + net as f64 * 1.5, 100.0, net, 1) + &pad(100.0 + (nets - 1 - net) as f64 * 1.5, 130.0, net, 2)).collect();
        let board = format!("(kicad_pcb (version 20260206) (generator \"pcbnew\") (generator_version \"10.0\") (general (thickness 1.6)) (paper \"A4\") (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user))\n(gr_rect (start 90 90) (end {} 140) (stroke (width 0.05) (type default)) (fill no) (layer \"Edge.Cuts\") (uuid \"eeeeeeee-0000-4000-8000-000000000001\"))\n{pads})\n", 110.0 + nets as f64 * 1.5);
        std::fs::write(dir.join("t.kicad_pro"), "{}").unwrap();
        std::fs::write(dir.join("t.kicad_pcb"), board).unwrap();
        dir.join("t.kicad_pro")
    }

    fn opened(client: &mut Client, project: &Path) {
        let (reply, failed) = client.call("open", json!({ "path": project }));
        assert!(!failed, "{reply}");
    }

    #[test]
    #[ignore = "release: scratch projects from route-bench contract"]
    fn the_mcp_autoroute_contract_on_scratch_boards() {
        let (path, row, report) = match std::env::var_os("KELVIN_CONTRACT_BOARD") {
            Some(path) => (PathBuf::from(path), std::env::var("KELVIN_CONTRACT_ROW").unwrap(), Some(std::env::var_os("KELVIN_CONTRACT_REPORT").unwrap())),
            None => (crossed_board("mcp-route-contract", 3), "crossed".to_owned(), None),
        };
        against(&mut crate::session::Session::new(None), &crate::surface::tools(), |client| {
            opened(client, &path);
            let call = |client: &mut Client, args: Value| {
                let (text, failed) = client.call("do", args);
                assert!(!failed, "{text}");
                text
            };
            let intent = call(
                client,
                json!({"code":"return kelvin.query('board.autoroute_intent',{limit:50})","verify":"none","wait":90}),
            );
            let full = call(
                client,
                json!({"code":"return kelvin.query('board.autoroute_intent',{limit:200,full:true})","verify":"none","wait":90}),
            );
            let field = |reply: &str, key: &str| {
                reply
                    .lines()
                    .find_map(|line| line.trim().strip_prefix(key).map(|value| value.trim().trim_matches('"').to_owned()))
            };
            let revision = field(&intent, "intent_rev:").expect("missing revision");
            let args = json!({"dry_run":true,"intent_rev":revision,"max_seconds":30});
            let code = format!("kelvin.apply('board.autoroute', {args}); return 1");
            let mut reply = call(client, json!({"code":code,"wait":1,"limit":600,"verify":"none"}));
            let mut running = 0;
            let mut stop = None;
            while reply.contains("state: running") {
                let job = field(&reply, "job:").unwrap();
                running = running.max(reply.len());
                let cancel = row == "onair" && stop.is_none();
                if cancel {
                    stop = Some(Instant::now());
                }
                reply = call(client, json!({"job":job,"wait":5,"stop":cancel}));
            }
            let elapsed = stop.map(|start| start.elapsed().as_secs_f64() * 1000.);
            let run = field(&reply, "run_id:").unwrap_or_else(|| panic!("missing run_id: {reply}"));
            let total: usize = field(&reply, "failed_total:").unwrap().parse().unwrap();
            let js = format!(
                r#"let n=0,c; do {{let p=kelvin.query('board.autoroute_failed',{{run_id:'{run}',limit:50,cursor:c}}); n+=p.failed.length;c=p.next_cursor;}} while(c);return n;"#
            );
            let pages = call(client, json!({"code":js,"verify":"none","wait":90}));
            let got = field(&pages, "result:").and_then(|x| x.parse::<usize>().ok());
            let mode = if row == "onair" { "discard" } else { "all" };
            let code = format!("return kelvin.apply('board.autoroute_accept',{{run_id:'{run}',mode:'{mode}'}}).output[0]");
            let accept = call(client, json!({"code":code,"verify":"none","wait":90}));
            assert_eq!(field(&accept, "held:").as_deref(), Some("false"), "{accept}");
            let data = json!({
                "identity": {"row":"contract", "board":row},
                "contract": {
                    "intent_bytes": intent.len(), "intent_full_bytes": full.len(),
                    "status_running_bytes": (running > 0).then_some(running),
                    "terminal_bytes": reply.len(), "accept_bytes": accept.len(),
                    "cancel_bytes": elapsed.map(|_| reply.len()), "cancel_ms": elapsed,
                    "failed_pages_cover_all": got == Some(total)
                }
            });
            assert_eq!(got, Some(total), "{pages}");
            assert!(
                intent.len() <= 8192 && full.len() <= 32768 && running <= 2048 && reply.len() <= 16384 && accept.len() <= 2048,
                "{data}"
            );
            if row == "onair" {
                assert!(elapsed.is_some() && reply.len() <= 4096, "{data}");
            }
            if let Some(report) = &report {
                serde_json::to_writer(std::fs::File::create_new(report).unwrap(), &data).unwrap();
            }
        });
    }

    #[test]
    fn stop_on_a_job_ends_the_router_and_keeps_the_routed_part() {
        let project = crossed_board("jobs-stop", 60);
        against(&mut crate::session::Session::new(None), &crate::surface::tools(), |client| {
            opened(client, &project);
            let (mut running, _) = client.call("do", json!({ "code": "kelvin.apply('board.autoroute', {}); return kelvin.find({kind: 'track'}).matches", "wait": 1, "limit": 900, "verify": "none" }));
            let reached = |reply: &str| reply.lines().find_map(|line| line.strip_prefix("phase: Routing ")?.split(' ').next()?.parse::<u32>().ok());
            loop {
                assert!(running.starts_with("job: j1\nstate: running\n"), "{running}");
                assert!(running.len() <= 2048, "{running}");
                if reached(&running).is_some_and(|connection| connection > 2) && running.contains("checkpoint: ") {
                    assert!(running.contains("ms, checked"), "{running}");
                    break;
                }
                running = client.call("do", json!({ "job": "j1", "wait": 1 })).0;
            }
            let (mut stopped, mut failed) = client.call("do", json!({ "job": "j1", "stop": true }));
            while stopped.starts_with("job: j1\nstate: running\n") {
                (stopped, failed) = client.call("do", json!({ "job": "j1", "wait": 30 }));
            }
            assert!(!failed && stopped.starts_with("job: j1\nstate: stopped\n"), "{stopped}");
            assert!(stopped.contains("stopped: stopped") && stopped.contains("connections not tried"), "{stopped}");
            assert!(stopped.contains("kelvin.apply('board.autoroute', {nets: ['N"), "{stopped}");
            let (kept, _) = client.call("do", json!({ "code": "return kelvin.find({kind: 'track'}).matches", "verify": "none" }));
            assert!(!kept.contains("result: 0"), "{kept}");
        });
    }

    #[test]
    fn a_sim_run_plan_step_runs_and_its_reply_is_capped() {
        let mut args = json!({ "command": ".tran 1u 1m", "signals": ["V(/out)"] });
        if kelvin_engine::sim::simulator::ngspice::Ngspice::locate_with(None).is_err() {
            let found = ["/opt/homebrew/lib/libngspice.dylib", "/usr/local/lib/libngspice.dylib"].into_iter().find(|path| Path::new(path).is_file()).expect("ngspice is not installed for this test");
            args["ngspice"] = json!(found);
        }
        let project = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../plugins/tests/fixtures/sim-divider/sim-divider.kicad_pro");
        let mut session = crate::session::Session::new(None);
        session.access = kelvin_ax::access::Access::new(kelvin_ax::access::Level::All);
        against(&mut session, &crate::surface::tools(), |client| {
            opened(client, &project);
            let (reply, failed) = client.call("do", json!({ "plan": [{ "command": "sim.run", "args": args }] }));
            assert!(!failed, "{reply}");
            assert!(reply.contains("command: sim.run"), "{reply}");
            assert!(reply.contains("ok: true"), "{reply}");
            assert!(reply.contains("truncated: true"), "{reply}");
            assert!(reply.len() <= 8_192, "{}", reply.len());
        });
    }

    #[test]
    fn a_limit_stops_the_router_and_says_so() {
        let project = crossed_board("jobs-limit", 60);
        against(&mut crate::session::Session::new(None), &crate::surface::tools(), |client| {
            opened(client, &project);
            let (reply, _) = client.call("do", json!({ "code": "kelvin.apply('board.autoroute', {}); return 1", "limit": 1, "verify": "none" }));
            assert!(reply.contains("stopped: time_limit") && reply.contains("limit: 600"), "{reply}");
        });
    }
}
