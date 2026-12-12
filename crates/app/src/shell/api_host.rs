// Port of KiCad 10.0.8 common/api/api_server.cpp (KICAD_API_SERVER: Start, Running, SocketPath) and
// common/dialogs/panel_plugin_settings.cpp (updateApiStatusText).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::Arc;
use std::time::Duration;

use kelvin_api::nng::{Callback, ConnectionClosed, RequestServer, StopHandle, default_socket_path};
use kelvin_api::server::{ApiServer, bad_request, busy_response, failure_bytes};
use kelvin_engine::core::{AppRequest, Engine};
use kelvin_engine::kiid::Kiid;

use rune::Waker;

use super::api_actions::knows_action;
use super::keymap::Action;
use super::{State, View};
use crate::shell::feedback::Kind;

struct Request {
    connection: u64,
    bytes: Vec<u8>,
    reply: Sender<Vec<u8>>,
    abandoned: Arc<AtomicBool>,
}

enum HostMessage {
    Request(Request),
    Closed(u64),
}

fn project_key(engine: &Engine) -> PathBuf {
    let design = engine.design();
    let key = if design.dir.as_os_str().is_empty() {
        design.board.as_ref().map(|(path, _)| path.clone()).unwrap_or_default()
    } else {
        design.dir.clone()
    };
    key.canonicalize().unwrap_or(key)
}

fn project_name(key: &Path) -> String {
    key.file_name().map_or_else(|| key.display().to_string(), |name| name.to_string_lossy().into_owned())
}

pub struct ApiHost {
    requests: Receiver<HostMessage>,
    enabled: Arc<AtomicBool>,
    stop: StopHandle,
    socket: String,
    token: String,
    servers: HashMap<PathBuf, ApiServer>,
    connections: HashMap<u64, PathBuf>,
}

const SOCKET_TAKEN: &str = "Another Kelvin or KiCad holds its socket. Quit it, then switch the server off and on in Preferences.";

fn why_off(error: &std::io::Error) -> String {
    use std::io::ErrorKind;
    let taken = matches!(error.kind(), ErrorKind::AddrInUse | ErrorKind::AlreadyExists) || (cfg!(windows) && error.kind() == ErrorKind::PermissionDenied);
    if taken { SOCKET_TAKEN.to_owned() } else { format!("It did not start: {error}") }
}

fn socket_path() -> std::io::Result<PathBuf> {
    let path = default_socket_path()?;
    #[cfg(test)]
    let path = {
        static HOSTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        path.with_file_name(format!("api-test-{}-{}.sock", std::process::id(), HOSTS.fetch_add(1, Ordering::Relaxed)))
    };
    Ok(path)
}

impl ApiHost {
    fn start(waker: Waker, path: &Path) -> std::io::Result<ApiHost> {
        let listener = RequestServer::bind(path)?;
        let socket = listener.socket_url();
        let stop = listener.stop_handle();
        let (send, requests) = channel::<HostMessage>();
        let enabled = Arc::new(AtomicBool::new(true));
        let on = enabled.clone();
        let token = Kiid::random().to_string();
        let answer_token = token.clone();
        let closed_send = send.clone();
        let callback: Box<Callback> = Box::new(move |connection, bytes| {
            if !on.load(Ordering::Relaxed) {
                return Vec::new();
            }
            let (reply, answer) = channel();
            let abandoned = Arc::new(AtomicBool::new(false));
            let request = Request { connection, bytes: bytes.to_vec(), reply, abandoned: Arc::clone(&abandoned) };
            if send.send(HostMessage::Request(request)).is_err() {
                return Vec::new();
            }
            waker();
            match answer.recv_timeout(Duration::from_secs(30)) {
                Ok(answer) => answer,
                Err(_) => {
                    abandoned.store(true, Ordering::Relaxed);
                    busy_response(&answer_token)
                }
            }
        });
        let closed: Box<ConnectionClosed> = Box::new(move |connection| {
            let _ = closed_send.send(HostMessage::Closed(connection));
        });
        std::thread::Builder::new().name("kelvin-api".into()).spawn(move || drop(listener.run(callback, closed)))?;
        Ok(ApiHost { requests, enabled, stop, socket, token, servers: HashMap::new(), connections: HashMap::new() })
    }

    pub fn running(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn socket(&self) -> &str {
        &self.socket
    }

}

impl Drop for ApiHost {
    fn drop(&mut self) {
        self.enabled.store(false, Ordering::Relaxed);
        self.stop.stop();
    }
}

impl State {
    fn run_app_request(&mut self, request: AppRequest) {
        match request {
            AppRequest::RunAction(name) => self.run_pcb_action(&name),
            AppRequest::MoveItems { ids, client, connection } => {
                self.set_view(View::Board);
                self.set_selection(ids.into_iter().collect());
                if self.ui.pointer.is_none()
                    && let Some((low, high)) = self.selection_bounds()
                {
                    self.ui.pointer = Some(super::tools::screen(self, kelvin_engine::geom::V2::new((low.x + high.x) / 2, (low.y + high.y) / 2)));
                }
                self.run(Action::Move);
                super::tools::edit::set_api_client(self, client, connection);
            }
        }
    }

    pub(super) fn stage_api_call(&mut self, connection: u64, client: &str, call: kelvin_engine::core::Call) {
        let mut staged = false;
        if let (Some(host), Some(engine)) = (&mut self.api, self.engine.as_ref()) {
            let key = project_key(engine);
            if let Some(server) = host.servers.get_mut(&key) {
                staged = server.stage_call(connection, client, call.clone());
            }
        }
        if staged {
            self.api_staged_shown = true;
        } else {
            self.engine_call(call);
        }
    }

    pub fn sync_api_server(&mut self) {
        let want = self.ui.common.api_enable_server;
        match (&self.api, want, self.waker.clone()) {
            (Some(_), false, _) => self.api = None,
            (None, true, Some(waker)) => self.start_api(waker, socket_path()),
            _ => {}
        }
    }

    pub fn start_api_for_plugin(&mut self) {
        if let (None, Some(waker)) = (&self.api, self.waker.clone()) {
            self.start_api(waker, socket_path());
        }
    }

    fn start_api(&mut self, waker: Waker, path: std::io::Result<PathBuf>) {
        match path.and_then(|path| ApiHost::start(waker, &path)) {
            Ok(host) => self.api = Some(Box::new(host)),
            Err(error) => {
                eprintln!("kelvin: the API server did not start: {error}");
                self.say(Kind::Refusal { near: None }, "API server is off", why_off(&error));
            }
        }
    }

    pub fn api_socket(&self) -> Option<String> {
        self.api.as_ref().filter(|host| host.running()).map(|host| host.socket().to_owned())
    }

    pub fn api_token(&self) -> Option<String> {
        self.api.as_ref().map(|host| host.token.clone())
    }

    fn take_selection_of_api(&mut self, before: &[Kiid], after: Vec<Kiid>) {
        let kept: HashSet<Kiid> = after.into_iter().collect();
        if kept == before.iter().copied().collect() {
            return;
        }
        let removed: HashSet<Kiid> = before.iter().filter(|id| !kept.contains(id)).copied().collect();
        let mut ids = kept;
        for component in &self.doc.components {
            if component.footprint_id.is_some_and(|footprint| removed.contains(&footprint)) || component.symbols.iter().any(|symbol| removed.contains(&symbol.id)) {
                for linked in component.footprint_id.into_iter().chain(component.symbols.iter().map(|symbol| symbol.id)) {
                    ids.remove(&linked);
                }
            }
        }
        self.set_selection(ids);
    }

    pub fn take_api(&mut self) -> bool {
        let selected: Vec<_> = self.selection_order.iter().filter(|id| self.selected.contains(id)).copied().collect();
        let Some(host) = self.api.as_mut() else { return false };
        let messages: Vec<HostMessage> = host.requests.try_iter().collect();
        if messages.is_empty() {
            return false;
        }
        let mut idle = Engine::empty();
        let engine = self.engine.as_mut().unwrap_or(&mut idle);
        engine.host_app(knows_action);
        let front_key = project_key(engine);
        let mut live: HashSet<PathBuf> = HashSet::new();
        live.insert(front_key.clone());
        for parked in self.workspace.parked() {
            if let Some(parked_engine) = parked.engine.as_ref() {
                live.insert(project_key(parked_engine));
            }
        }
        host.servers.retain(|key, _| live.contains(key));
        let before = engine.revision();
        let known_markers: std::collections::HashSet<_> = engine.design().board.as_ref().map(|(_, board)| board.markers.iter().map(|marker| marker.uuid).collect()).unwrap_or_default();
        for message in messages {
            match message {
                HostMessage::Closed(connection) => {
                    for server in host.servers.values_mut() {
                        server.connection_closed(connection);
                    }
                    host.connections.remove(&connection);
                }
                HostMessage::Request(request) => {
                    if request.abandoned.load(Ordering::Relaxed) {
                        continue;
                    }
                    if let Some(bound) = host.connections.get(&request.connection).cloned()
                        && bound != front_key
                    {
                        let text = if host.servers.contains_key(&bound) {
                            format!("this session belongs to {}, which is not in front; switch back to it", project_name(&bound))
                        } else {
                            "the project of this session was closed".to_string()
                        };
                        let _ = request.reply.send(failure_bytes(&host.token, bad_request(text)));
                        continue;
                    }
                    host.connections.entry(request.connection).or_insert_with(|| front_key.clone());
                    let token = host.token.clone();
                    let server = host.servers.entry(front_key.clone()).or_insert_with(|| ApiServer::for_session(engine, &token));
                    server.set_selection(selected.clone());
                    let _ = request.reply.send(server.handle_with(engine, request.connection, &request.bytes));
                }
            }
        }
        let (staged_left, selection_after) =
            host.servers.get(&front_key).map_or((0, selected.clone()), |server| (server.staged_calls(), server.selection()));
        let changed = engine.revision() != before;
        let injected: Vec<_> = engine.design().board.as_ref().map(|(_, board)| board.markers.iter().filter(|marker| !known_markers.contains(&marker.uuid)).cloned().collect()).unwrap_or_default();
        let requests = engine.take_app_requests();
        let discarded = self.api_staged_shown && staged_left == 0;
        if discarded {
            self.api_staged_shown = false;
        }
        self.take_selection_of_api(&selected, selection_after);
        if changed || discarded {
            self.show_layers();
            self.rebuild_sheet();
        }
        if !injected.is_empty() {
            self.list_injected_markers(injected);
        }
        for request in requests {
            self.run_app_request(request);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use kelvin_engine::core::AppRequest;

    use crate::shell::plot_board_tests::board_copy;

    #[test]
    fn run_action_runs_the_action_of_the_name_and_interactive_move_starts_the_move_tool_on_the_items() {
        let (directory, mut s) = board_copy("api-actions");
        let grid = crate::shell::tools::grid_shown(&s);
        s.run_app_request(AppRequest::RunAction("common.Control.toggleGrid".to_owned()));
        assert_eq!(crate::shell::tools::grid_shown(&s), !grid, "the action of the name ran");
        let footprint = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].uuid;
        assert!(s.tools.active.is_none());
        s.run_app_request(AppRequest::MoveItems { ids: vec![footprint], client: "test".to_owned(), connection: 1 });
        assert!(s.selected.contains(&footprint), "the item is selected, with the symbol that belongs to it");
        assert!(s.tools.active.is_some(), "the move tool runs on the selection");
        let _ = std::fs::remove_dir_all(&directory);
    }
    #[test]
    fn kux_a_client_that_runs_the_save_action_writes_the_board_through_the_save_queue() {
        let (directory, mut s) = board_copy("kux-api-save");
        assert!(crate::shell::api_actions::knows_action("common.Control.save"), "RunAction refuses the save action");
        let engine = s.engine.as_mut().unwrap();
        let file = engine.design().board.as_ref().unwrap().0.clone();
        engine.mark_unsaved(kelvin_engine::core::DocId::Board);
        let before = std::fs::metadata(&file).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));
        s.run_app_request(AppRequest::RunAction("common.Control.save".to_owned()));
        assert!(!s.engine.as_ref().unwrap().modified().contains(&kelvin_engine::core::DocId::Board), "the board is still unsaved");
        assert_ne!(std::fs::metadata(&file).unwrap().modified().unwrap(), before, "the board file was not written");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_client_on_the_socket_runs_an_action_and_starts_the_move_tool_in_the_app() {
        use kelvin_api::kiapi::board::commands as bc;
        use kelvin_api::kiapi::common::ApiStatusCode;
        use kelvin_api::kiapi::common::commands as cmd;
        use kelvin_api::kiapi::common::types as ct;
        use kelvin_api::nng::RequestClient;
        use kelvin_api::server::{request_bytes, response_status_code};
        let (directory, mut s) = board_copy("api-socket-actions");
        s.waker = Some(std::sync::Arc::new(|| {}));
        s.ui.common.api_enable_server = true;
        s.sync_api_server();
        let socket = s.api_socket().expect("the API server of the app starts");
        let token = s.api_token().expect("the session has a token");
        let path = std::path::PathBuf::from(socket.strip_prefix("ipc://").expect("an ipc url"));
        let ask = |s: &mut crate::shell::State, bytes: Vec<u8>| {
            let path = path.clone();
            let client = std::thread::spawn(move || RequestClient::dial(&path).expect("the client connects").request(&bytes).expect("the server answers"));
            while !client.is_finished() {
                s.take_api();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            client.join().expect("the client ends")
        };
        let grid = crate::shell::tools::grid_shown(&s);
        let reply = ask(&mut s, request_bytes(&token, "test", &cmd::RunAction { action: "common.Control.toggleGrid".to_owned() }));
        assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32));
        assert_eq!(crate::shell::tools::grid_shown(&s), !grid, "the action of the request ran in the app");
        let footprint = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].uuid;
        let board = ct::DocumentSpecifier { r#type: ct::DocumentType::DoctypePcb as i32, project: None, identifier: Some(ct::document_specifier::Identifier::BoardFilename("pic_programmer.kicad_pcb".to_owned())) };
        let reply = ask(&mut s, request_bytes(&token, "test", &bc::InteractiveMoveItems { board: Some(board), items: vec![ct::Kiid { value: footprint.to_string() }] }));
        assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32));
        assert!(s.selected.contains(&footprint), "the item of the request is selected");
        assert!(s.tools.active.is_some(), "the move tool runs on it");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_move_that_a_client_starts_is_staged_in_its_commit_and_becomes_one_undo_entry_when_the_commit_ends() {
        use kelvin_api::kiapi::board::commands as bc;
        use kelvin_api::kiapi::common::ApiStatusCode;
        use kelvin_api::kiapi::common::commands as cmd;
        use kelvin_api::kiapi::common::types as ct;
        use kelvin_api::server::{request_bytes, response_status_code};
        let (directory, mut s) = board_copy("api-staged-move");
        let (token, path) = started_api(&mut s);
        let client = persistent_client(&path);
        let ask = |s: &mut crate::shell::State, bytes: Vec<u8>| client.request(s, bytes);
        let board = ct::DocumentSpecifier { r#type: ct::DocumentType::DoctypePcb as i32, project: None, identifier: Some(ct::document_specifier::Identifier::BoardFilename("pic_programmer.kicad_pcb".to_owned())) };
        let header = || Some(ct::ItemHeader { document: Some(board.clone()), container: None, field_mask: None });
        let footprint = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].uuid;
        let state = |s: &crate::shell::State| {
            let engine = s.engine.as_ref().unwrap();
            (engine.undo_depth(), engine.design().board.as_ref().unwrap().1.footprints[0].pos)
        };
        let (depth, start) = state(&s);
        let reply = ask(&mut s, request_bytes(&token, "script", &cmd::BeginCommit { header: header() }));
        assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32));
        let id = kelvin_api::server::response_message::<cmd::BeginCommitResponse>(&reply).expect("the response unpacks").id.expect("a commit id");
        let reply = ask(&mut s, request_bytes(&token, "script", &bc::InteractiveMoveItems { board: Some(board.clone()), items: vec![ct::Kiid { value: footprint.to_string() }] }));
        assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32));
        assert!(s.tools.active.is_some(), "the move tool runs on the item");
        let at = s.ui.pointer.expect("the tool has a pointer");
        crate::shell::tools::edit::moved(&mut s, [at[0] + 80.0, at[1] + 40.0], rune::Mods::default());
        crate::shell::tools::edit::commit(&mut s);
        assert!(s.tools.active.is_none(), "the click ends the tool");
        assert_eq!(state(&s), (depth, start), "the move waits in the commit of the client, and the history has no entry for it");
        let reply = ask(&mut s, request_bytes(&token, "script", &cmd::EndCommit { header: header(), id: Some(id), action: cmd::CommitAction::CmaCommit as i32, message: "Moved by script".to_owned() }));
        assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32));
        let (after, moved) = state(&s);
        assert_eq!(after, depth + 1, "the end of the commit writes one entry");
        assert_ne!(moved, start, "the footprint is where the user dropped it");
        assert_eq!(s.engine.as_mut().unwrap().undo().expect("the entry").description, "Undo Moved by script");
        let _ = std::fs::remove_dir_all(&directory);
    }

    struct PersistentClient {
        send: std::sync::mpsc::Sender<(Vec<u8>, std::sync::mpsc::Sender<Vec<u8>>)>,
    }

    fn persistent_client(path: &std::path::Path) -> PersistentClient {
        use kelvin_api::nng::RequestClient;
        let (send, recv) = std::sync::mpsc::channel::<(Vec<u8>, std::sync::mpsc::Sender<Vec<u8>>)>();
        let path = path.to_path_buf();
        std::thread::spawn(move || {
            let mut client = RequestClient::dial(&path).expect("the persistent client connects");
            while let Ok((bytes, reply)) = recv.recv() {
                let answer = client.request(&bytes).unwrap_or_default();
                let _ = reply.send(answer);
            }
        });
        PersistentClient { send }
    }

    impl PersistentClient {
        fn request(&self, s: &mut crate::shell::State, bytes: Vec<u8>) -> Vec<u8> {
            let (reply_send, reply_recv) = std::sync::mpsc::channel();
            self.send.send((bytes, reply_send)).expect("the client thread runs");
            loop {
                match reply_recv.try_recv() {
                    Ok(answer) => return answer,
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        s.take_api();
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => return Vec::new(),
                }
            }
        }
    }

    #[test]
    fn a_taken_socket_leaves_the_api_off_and_says_why() {
        let path = super::socket_path().expect("a socket path");
        let _first = kelvin_api::nng::RequestServer::bind(&path).expect("the first instance binds");
        let mut s = crate::shell::State::blank();
        s.start_api(std::sync::Arc::new(|| {}), Ok(path.clone()));
        assert!(s.api_socket().is_none());
        let notice = s.ui.toasts.last().expect("a notice");
        assert_eq!((notice.title.as_str(), notice.detail.as_str()), ("API server is off", super::SOCKET_TAKEN));
        let _ = std::fs::remove_file(path);
    }

    fn started_api(s: &mut crate::shell::State) -> (String, std::path::PathBuf) {
        s.waker = Some(std::sync::Arc::new(|| {}));
        s.ui.common.api_enable_server = true;
        s.sync_api_server();
        let socket = s.api_socket().expect("the API server of the app starts");
        let token = s.api_token().expect("the session has a token");
        (token, std::path::PathBuf::from(socket.strip_prefix("ipc://").expect("an ipc url")))
    }

    #[test]
    fn the_token_survives_a_document_switch() {
        let (directory, mut s) = board_copy("api-token-switch");
        let (token, _) = started_api(&mut s);
        let (other_directory, mut other) = board_copy("api-token-other");
        s.engine = other.engine.take();
        let switched = s.api_token().expect("the session has a token");
        assert_eq!(switched, token, "one token for the life of the server");
        let _ = std::fs::remove_dir_all(&directory);
        let _ = std::fs::remove_dir_all(&other_directory);
    }

    #[test]
    fn a_session_cannot_edit_the_project_in_front_if_it_is_another() {
        use kelvin_api::kiapi::board::commands as bc;
        use kelvin_api::kiapi::common::ApiStatusCode;
        use kelvin_api::kiapi::common::commands as cmd;
        use kelvin_api::kiapi::common::types as ct;
        use kelvin_api::server::{bad_request, failure_bytes, request_bytes, response_status_code};
        let (directory, mut s) = board_copy("api-session-front-a");
        let (token, path) = started_api(&mut s);
        let footprint = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].uuid;
        let bound = super::project_name(&super::project_key(s.engine.as_ref().unwrap()));
        let client = persistent_client(&path);
        let reply = client.request(&mut s, request_bytes(&token, "test", &cmd::Ping {}));
        assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32), "the first request binds the session");
        let (other_directory, mut other) = board_copy("api-session-front-b");
        super::super::workspace::park_and_add(&mut s);
        s.engine = other.engine.take();
        let start = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].pos;
        let board = ct::DocumentSpecifier {
            r#type: ct::DocumentType::DoctypePcb as i32,
            project: None,
            identifier: Some(ct::document_specifier::Identifier::BoardFilename("pic_programmer.kicad_pcb".to_owned())),
        };
        let header = Some(ct::ItemHeader { document: Some(board), container: None, field_mask: None });
        let reply = client.request(
            &mut s,
            request_bytes(
                &token,
                "test",
                &bc::KelvinMoveItems {
                    header,
                    items: vec![ct::Kiid { value: footprint.to_string() }],
                    delta: Some(ct::Vector2 { x_nm: 1_000_000, y_nm: 0 }),
                },
            ),
        );
        let refusal = format!("this session belongs to {bound}, which is not in front; switch back to it");
        assert_eq!(reply, failure_bytes(&token, bad_request(refusal)));
        assert_eq!(
            s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].pos,
            start,
            "the project in front is unchanged"
        );
        drop(client);
        let _ = std::fs::remove_dir_all(&directory);
        let _ = std::fs::remove_dir_all(&other_directory);
    }

    #[test]
    fn a_commit_begun_before_a_document_switch_answers_that_its_project_was_closed() {
        use kelvin_api::kiapi::common::ApiStatusCode;
        use kelvin_api::kiapi::common::commands as cmd;
        use kelvin_api::kiapi::common::types as ct;
        use kelvin_api::server::{bad_request, failure_bytes, request_bytes, response_message, response_status_code};
        let (directory, mut s) = board_copy("api-commit-switch-a");
        let (token, path) = started_api(&mut s);
        let client = persistent_client(&path);
        let board = ct::DocumentSpecifier {
            r#type: ct::DocumentType::DoctypePcb as i32,
            project: None,
            identifier: Some(ct::document_specifier::Identifier::BoardFilename("pic_programmer.kicad_pcb".to_owned())),
        };
        let header = || Some(ct::ItemHeader { document: Some(board.clone()), container: None, field_mask: None });
        let reply = client.request(&mut s, request_bytes(&token, "script", &cmd::BeginCommit { header: header() }));
        assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32));
        let id = response_message::<cmd::BeginCommitResponse>(&reply).expect("the response unpacks").id.expect("a commit id");
        let (other_directory, mut other) = board_copy("api-commit-switch-b");
        s.engine = other.engine.take();
        let reply = client.request(
            &mut s,
            request_bytes(
                &token,
                "script",
                &cmd::EndCommit { header: header(), id: Some(id), action: cmd::CommitAction::CmaCommit as i32, message: "late".to_owned() },
            ),
        );
        assert_eq!(reply, failure_bytes(&token, bad_request("the project of this session was closed")));
        drop(client);
        let _ = std::fs::remove_dir_all(&directory);
        let _ = std::fs::remove_dir_all(&other_directory);
    }
}
