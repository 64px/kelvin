use std::io::{BufRead, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

const PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

pub struct Tool<S> {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub call: fn(&mut S, &str, Value) -> Result<ToolOutput, String>,
}

#[derive(Default)]
pub struct ToolOutput {
    pub text: String,
    pub png_base64: Vec<String>,
}

impl ToolOutput {
    pub fn json(value: Value) -> ToolOutput {
        ToolOutput { text: value.to_string(), png_base64: Vec::new() }
    }
}

pub trait Recover {
    fn recover(&mut self);
    fn canceller(&self) -> Option<Arc<dyn Fn() + Send + Sync>> {
        None
    }
}

fn called<S: Recover>(session: &mut S, tool: &Tool<S>, arguments: Value) -> Result<ToolOutput, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (tool.call)(session, &tool.name, arguments))).unwrap_or_else(|panic| {
        session.recover();
        let cause = panic.downcast_ref::<String>().map(String::as_str).or_else(|| panic.downcast_ref::<&str>().copied()).unwrap_or("no message");
        Err(format!("Kelvin failed inside {}: {cause}. The design that this server held was closed without a save; open it again", tool.name))
    })
}

enum Incoming {
    Line(String),
    TooLarge,
    InvalidUtf8,
}

pub fn serve<S: Recover + Send>(session: &mut S, tools: &[Tool<S>], instructions: &str, input: impl BufRead + Send, output: impl Write) -> std::io::Result<()> {
    let (send, lines) = std::sync::mpsc::channel::<std::io::Result<Incoming>>();
    let mut outcome = Ok(());
    std::thread::scope(|scope| {
        scope.spawn(move || {
            let mut input = input;
            loop {
                let mut buffer: Vec<u8> = Vec::new();
                let mut too_large = false;
                let mut at_eof = false;
                let mut lined = false;
                while !lined {
                    let available = match input.fill_buf() {
                        Ok(available) => available,
                        Err(error) => {
                            let _ = send.send(Err(error));
                            return;
                        }
                    };
                    if available.is_empty() {
                        at_eof = true;
                        break;
                    }
                    let newline = available.iter().position(|&byte| byte == b'\n');
                    let take = newline.map_or(available.len(), |at| at + 1);
                    if !too_large && buffer.len() + take > kelvin_ax::attach::MAX_LINE_BYTES {
                        too_large = true;
                        buffer.clear();
                    }
                    if !too_large {
                        buffer.extend_from_slice(&available[..take]);
                    }
                    lined = newline.is_some();
                    input.consume(take);
                }
                if at_eof && buffer.is_empty() && !too_large {
                    break;
                }
                let item = if too_large {
                    Incoming::TooLarge
                } else {
                    match std::str::from_utf8(&buffer) {
                        Err(_) => Incoming::InvalidUtf8,
                        Ok(text) => Incoming::Line(text.to_owned()),
                    }
                };
                if send.send(Ok(item)).is_err() {
                    break;
                }
            }
        });
        outcome = run(session, tools, instructions, &lines, output);
    });
    outcome
}

fn write_line(output: &mut impl Write, value: &Value) -> std::io::Result<()> {
    writeln!(output, "{value}")?;
    output.flush()
}

fn run<S: Recover + Send>(session: &mut S, tools: &[Tool<S>], instructions: &str, lines: &std::sync::mpsc::Receiver<std::io::Result<Incoming>>, mut output: impl Write) -> std::io::Result<()> {
    let mut pending: std::collections::VecDeque<Incoming> = std::collections::VecDeque::new();
    loop {
        let incoming = match pending.pop_front() {
            Some(incoming) => incoming,
            None => match lines.recv() {
                Ok(Ok(incoming)) => incoming,
                Ok(Err(error)) => return Err(error),
                Err(_) => return Ok(()),
            },
        };
        let line = match incoming {
            Incoming::Line(line) => line,
            Incoming::TooLarge => {
                write_line(&mut output, &error_response(Value::Null, -32600, "request too large"))?;
                continue;
            }
            Incoming::InvalidUtf8 => {
                write_line(&mut output, &error_response(Value::Null, -32700, "the request is not valid UTF-8"))?;
                continue;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        let request: Value = match serde_json::from_str(&line) {
            Ok(request) => request,
            Err(error) => {
                write_line(&mut output, &error_response(Value::Null, -32700, &error.to_string()))?;
                continue;
            }
        };
        if request["method"].as_str() == Some("tools/call") && request.get("id").is_some() {
            let id = request["id"].clone();
            let name = request["params"]["name"].as_str().unwrap_or_default();
            let Some(tool) = tools.iter().find(|tool| tool.name == name) else {
                if let Some(response) = handle_message(session, tools, instructions, &request) {
                    write_line(&mut output, &response)?;
                }
                continue;
            };
            let arguments = request["params"].get("arguments").cloned().unwrap_or_else(|| json!({}));
            let canceller = session.canceller();
            let cancelled = Arc::new(AtomicBool::new(false));
            let flag = cancelled.clone();
            let (answer, input_error, output_error) = std::thread::scope(|scope| {
                let session = &mut *session;
                let worker = scope.spawn(move || called(session, tool, arguments));
                let mut input_error: Option<std::io::Error> = None;
                let mut output_error: Option<std::io::Error> = None;
                while !worker.is_finished() {
                    match lines.recv_timeout(Duration::from_millis(20)) {
                        Ok(Ok(Incoming::TooLarge)) => {
                            if let Err(error) = write_line(&mut output, &error_response(Value::Null, -32600, "request too large")) {
                                output_error = Some(error);
                                break;
                            }
                        }
                        Ok(Ok(Incoming::InvalidUtf8)) => {
                            if let Err(error) = write_line(&mut output, &error_response(Value::Null, -32700, "the request is not valid UTF-8")) {
                                output_error = Some(error);
                                break;
                            }
                        }
                        Ok(Ok(Incoming::Line(text))) => {
                            if text.trim().is_empty() {
                                continue;
                            }
                            let failed = match serde_json::from_str::<Value>(&text) {
                                Ok(next) => {
                                    let method = next["method"].as_str().unwrap_or_default();
                                    if method == "ping" {
                                        match next.get("id").cloned() {
                                            Some(next_id) => write_line(&mut output, &json!({ "jsonrpc": "2.0", "id": next_id, "result": {} })).err(),
                                            None => None,
                                        }
                                    } else if method == "notifications/cancelled" {
                                        if next["params"]["requestId"] == id {
                                            flag.store(true, Ordering::SeqCst);
                                            if let Some(cancel) = &canceller {
                                                cancel();
                                            }
                                        }
                                        None
                                    } else {
                                        let mut waited = Duration::ZERO;
                                        while !worker.is_finished() && waited < Duration::from_millis(20) {
                                            std::thread::sleep(Duration::from_millis(1));
                                            waited += Duration::from_millis(1);
                                        }
                                        if worker.is_finished() || flag.load(Ordering::SeqCst) {
                                            pending.push_back(Incoming::Line(text));
                                            None
                                        } else {
                                            match next.get("id").cloned() {
                                                Some(next_id) => write_line(&mut output, &error_response(next_id, -32000, "a call is in progress")).err(),
                                                None => None,
                                            }
                                        }
                                    }
                                }
                                Err(error) => write_line(&mut output, &error_response(Value::Null, -32700, &error.to_string())).err(),
                            };
                            if let Some(error) = failed {
                                output_error = Some(error);
                                break;
                            }
                        }
                        Ok(Err(error)) => {
                            input_error = Some(error);
                            break;
                        }
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
                let answer = worker.join().unwrap_or_else(|_| Err("the call did not finish".to_string()));
                (answer, input_error, output_error)
            });
            if let Some(error) = output_error {
                return Err(error);
            }
            if !cancelled.load(Ordering::SeqCst) {
                let result = match answer {
                    Ok(out) => tool_result(out),
                    Err(message) => json!({ "content": [{ "type": "text", "text": message }], "isError": true }),
                };
                write_line(&mut output, &json!({ "jsonrpc": "2.0", "id": id, "result": result }))?;
            }
            if let Some(error) = input_error {
                return Err(error);
            }
            continue;
        }
        if let Some(response) = handle_message(session, tools, instructions, &request) {
            write_line(&mut output, &response)?;
        }
    }
}

fn handle_message<S: Recover>(session: &mut S, tools: &[Tool<S>], instructions: &str, message: &Value) -> Option<Value> {
    match message {
        Value::Array(items) => {
            if items.is_empty() {
                return Some(error_response(Value::Null, -32600, "empty batch"));
            }
            let replies: Vec<Value> = items.iter().filter_map(|item| handle(session, tools, instructions, item)).collect();
            (!replies.is_empty()).then_some(Value::Array(replies))
        }
        single => handle(session, tools, instructions, single),
    }
}

fn handle<S: Recover>(session: &mut S, tools: &[Tool<S>], instructions: &str, request: &Value) -> Option<Value> {
    let method = request["method"].as_str().unwrap_or_default();
    let params = &request["params"];
    let id = request.get("id").cloned()?;
    let result = match method {
        "initialize" => {
            let requested = params["protocolVersion"].as_str().unwrap_or_default();
            let version = PROTOCOL_VERSIONS.iter().find(|v| **v == requested).unwrap_or(&PROTOCOL_VERSIONS[0]);
            let mut reply = json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "kelvin", "version": env!("CARGO_PKG_VERSION") },
            });
            if !instructions.is_empty() {
                reply["instructions"] = json!(instructions);
            }
            reply
        }
        "ping" => json!({}),
        "tools/list" => {
            let listed: Vec<Value> = tools
                .iter()
                .map(|tool| json!({ "name": tool.name, "description": tool.description, "inputSchema": tool.input_schema }))
                .collect();
            json!({ "tools": listed })
        }
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let listed: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
            if name.is_empty() {
                return Some(error_response(id, -32602, &format!("tools/call needs params.name; the tools of this session are: {}", listed.join(", "))));
            }
            let Some(tool) = tools.iter().find(|tool| tool.name == name) else {
                return Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": { "content": [{ "type": "text", "text": format!("unknown tool: {name}. The tools of this session are: {}. Call one of those", listed.join(", ")) }], "isError": true },
                }));
            };
            let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match called(session, tool, arguments) {
                Ok(out) => tool_result(out),
                Err(message) => json!({ "content": [{ "type": "text", "text": message }], "isError": true }),
            }
        }
        _ => return Some(error_response(id, -32601, &format!("method not found: {method}"))),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn tool_result(out: ToolOutput) -> Value {
    let mut content: Vec<Value> = Vec::new();
    if !out.text.is_empty() {
        content.push(json!({ "type": "text", "text": out.text }));
    }
    for png in out.png_base64 {
        content.push(json!({ "type": "image", "data": png, "mimeType": "image/png" }));
    }
    json!({ "content": content, "isError": false })
}

fn error_response(id: Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_schema() -> Value {
        json!({ "type": "object", "properties": { "by": { "type": "integer" } }, "required": ["by"] })
    }

    fn add(total: &mut i64, _: &str, arguments: Value) -> Result<ToolOutput, String> {
        let by = arguments["by"].as_i64().ok_or("`by` must be an integer")?;
        *total += by;
        Ok(ToolOutput { text: format!("total: {total}"), png_base64: vec![kelvin_ax::ax::base64(&[1, 2, 3, 4])] })
    }

    impl Recover for i64 {
        fn recover(&mut self) {
            *self = 0;
        }
    }

    fn fails(_: &mut i64, _: &str, _: Value) -> Result<ToolOutput, String> {
        panic!("a broken invariant")
    }

    #[test]
    fn a_tool_that_panics_is_an_error_reply_and_the_server_goes_on() {
        let tool = |name: &str, call| Tool { name: name.to_string(), description: String::new(), input_schema: add_schema(), call };
        let tools = [tool("fails", fails), tool("add", add)];
        let input = [r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"fails"}}"#, r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"add","arguments":{"by":5}}}"#].join("\n");
        let (mut total, mut output) = (7, Vec::new());
        serve(&mut total, &tools, "", input.as_bytes(), &mut output).unwrap();
        let replies: Vec<Value> = String::from_utf8(output).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(replies[0]["result"]["isError"], true);
        assert!(replies[0]["result"]["content"][0]["text"].as_str().unwrap().contains("a broken invariant"));
        assert_eq!(replies[1]["result"]["content"][0]["text"], "total: 5");
    }

    struct Blocker {
        started: std::sync::mpsc::Sender<()>,
        release: std::sync::mpsc::Receiver<()>,
    }

    impl Recover for Blocker {
        fn recover(&mut self) {}
    }

    fn blocks(session: &mut Blocker, _: &str, _: Value) -> Result<ToolOutput, String> {
        let _ = session.started.send(());
        let _ = session.release.recv();
        Ok(ToolOutput { text: "unblocked".to_string(), png_base64: Vec::new() })
    }

    struct Shared(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

    impl std::io::Write for Shared {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn the_request_after_a_cancel_is_answered_not_refused() {
        use std::time::Duration;

        let tools = [Tool { name: "blocks".to_string(), description: String::new(), input_schema: add_schema(), call: blocks }];
        let (started_send, started) = std::sync::mpsc::channel();
        let (release_send, release) = std::sync::mpsc::channel();
        let mut blocker = Blocker { started: started_send, release };
        let output = Shared(std::sync::Arc::new(std::sync::Mutex::new(Vec::new())));
        let written = output.0.clone();
        let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"blocks\"}}\n{\"jsonrpc\":\"2.0\",\"method\":\"notifications/cancelled\",\"params\":{\"requestId\":1}}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n";
        std::thread::scope(|scope| {
            let server = scope.spawn(move || serve(&mut blocker, &tools, "", input.as_bytes(), output));
            started.recv_timeout(Duration::from_secs(10)).expect("the blocking tool started");
            std::thread::sleep(Duration::from_millis(200));
            let _ = release_send.send(());
            server.join().unwrap().unwrap();
        });
        let text = String::from_utf8(written.lock().unwrap().clone()).unwrap();
        let replies: Vec<Value> = text.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(replies.len(), 1, "the cancelled call is not answered: {text}");
        assert_eq!(replies[0]["id"], 2);
        assert_eq!(replies[0]["result"]["tools"][0]["name"], "blocks", "{text}");
    }

    #[test]
    fn ping_is_answered_while_a_call_waits() {
        use std::time::{Duration, Instant};

        let tools = [Tool { name: "blocks".to_string(), description: String::new(), input_schema: add_schema(), call: blocks }];
        let (started_send, started) = std::sync::mpsc::channel();
        let (release_send, release) = std::sync::mpsc::channel();
        let mut blocker = Blocker { started: started_send, release };
        let output = Shared(std::sync::Arc::new(std::sync::Mutex::new(Vec::new())));
        let written = output.0.clone();
        let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"blocks\"}}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\n";
        std::thread::scope(|scope| {
            let server = scope.spawn(move || serve(&mut blocker, &tools, "", input.as_bytes(), output));
            started.recv_timeout(Duration::from_secs(10)).expect("the blocking tool started");
            let deadline = Instant::now() + Duration::from_secs(10);
            let mut ping_first = false;
            while Instant::now() < deadline {
                let text = String::from_utf8(written.lock().unwrap().clone()).unwrap();
                if text.lines().any(|line| serde_json::from_str::<Value>(line).is_ok_and(|reply| reply["id"] == 2)) {
                    ping_first = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = release_send.send(());
            server.join().unwrap().unwrap();
            let text = String::from_utf8(written.lock().unwrap().clone()).unwrap();
            let replies: Vec<Value> = text.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
            assert!(ping_first, "the ping was not answered while the call waited: {text}");
            assert_eq!(replies[0]["id"], 2);
            assert_eq!(replies[1]["id"], 1);
            assert_eq!(replies[1]["result"]["content"][0]["text"], "unblocked");
        });
    }

    #[test]
    fn a_client_session_lists_and_calls_tools() {
        let tools = [Tool { name: "add".to_string(), description: "Adds to the total.".to_string(), input_schema: add_schema(), call: add }];
        let input = [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"add","arguments":{"by":5}}}"#,
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"add","arguments":{}}}"#,
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"missing"}}"#,
            "not json",
        ]
        .join("\n");
        let mut total = 0;
        let mut output = Vec::new();
        serve(&mut total, &tools, "Adds numbers.", input.as_bytes(), &mut output).unwrap();
        let replies: Vec<Value> = String::from_utf8(output).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();

        assert_eq!(replies.len(), 6);
        assert_eq!(replies[0]["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(replies[0]["result"]["instructions"], "Adds numbers.");
        assert_eq!(replies[1]["result"]["tools"][0]["inputSchema"]["required"][0], "by");
        assert_eq!(replies[2]["result"]["content"][0]["text"], "total: 5");
        assert_eq!(replies[2]["result"]["content"][1]["data"], "AQIDBA==");
        assert!(replies[2]["result"].get("structuredContent").is_none());
        assert_eq!(replies[3]["result"]["isError"], true);
        assert_eq!(replies[3]["result"]["content"][0]["text"], "`by` must be an integer");
        assert_eq!(replies[4]["result"]["isError"], true);
        assert_eq!(replies[4]["result"]["content"][0]["text"], "unknown tool: missing. The tools of this session are: add. Call one of those");
        assert_eq!(replies[5]["error"]["code"], -32700);
        assert_eq!(total, 5);
    }

    #[test]
    fn a_line_that_is_not_utf8_gets_a_parse_error_and_the_next_line_is_served() {
        let tools: [Tool<i64>; 0] = [];
        let mut input: Vec<u8> = vec![0xff, b'\n'];
        input.extend_from_slice(br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#);
        input.push(b'\n');
        let mut total = 0;
        let mut output = Vec::new();
        serve(&mut total, &tools, "", input.as_slice(), &mut output).unwrap();
        let replies: Vec<Value> = String::from_utf8(output).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(replies.len(), 2);
        assert_eq!(replies[0]["error"]["code"], -32700);
        assert_eq!(replies[0]["error"]["message"], "the request is not valid UTF-8");
        assert_eq!(replies[1], json!({ "jsonrpc": "2.0", "id": 1, "result": {} }));
    }

    #[test]
    fn a_batch_is_answered_element_by_element() {
        let tools: [Tool<i64>; 0] = [];
        let input = concat!(
            r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"notifications/initialized"},{"jsonrpc":"2.0","id":2,"method":"ping"}]"#,
            "\n",
            "[]\n",
            r#"[{"jsonrpc":"2.0","method":"notifications/initialized"}]"#,
            "\n",
        );
        let mut total = 0;
        let mut output = Vec::new();
        serve(&mut total, &tools, "", input.as_bytes(), &mut output).unwrap();
        let replies: Vec<Value> = String::from_utf8(output).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(replies.len(), 2, "a batch of only notifications gets no reply");
        assert_eq!(replies[0].as_array().unwrap().len(), 2);
        assert_eq!(replies[0][0]["id"], 1);
        assert_eq!(replies[0][1]["id"], 2);
        assert_eq!(replies[1]["error"]["code"], -32600);
        assert_eq!(replies[1]["error"]["message"], "empty batch");
    }
}
