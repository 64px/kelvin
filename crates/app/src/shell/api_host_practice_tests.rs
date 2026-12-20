use super::tests::{board_document, persistent_client, started_api};
use crate::shell::plot_board_tests::board_copy;

#[test]
fn the_host_refuses_every_client_for_the_whole_practice_and_the_original_sessions_come_back_with_their_staged_work() {
    use kelvin_api::kiapi::common::ApiStatusCode;
    use kelvin_api::kiapi::common::commands as cmd;
    use kelvin_api::kiapi::common::types as ct;
    use kelvin_api::server::{request_bytes, response_message, response_status_code};
    let (directory, mut s) = board_copy("api-practice");
    s.ui.window_size = [1440.0, 900.0];
    let (token, path) = started_api(&mut s);
    let origin = persistent_client(&path);
    let header = || Some(ct::ItemHeader { document: Some(board_document()), container: None, field_mask: None });
    let reply = origin.request(&mut s, request_bytes(&token, "script", &cmd::BeginCommit { header: header() }));
    assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32));
    let commit = response_message::<cmd::BeginCommitResponse>(&reply).expect("the response unpacks").id.expect("a commit id");
    let board = std::fs::read(directory.join("pic_programmer.kicad_pcb")).unwrap();
    s.begin_tour().expect("the practice board opens");
    let copy = directory.join("copy-made-by-a-client.kicad_pcb");
    let save = || request_bytes(&token, "script", &cmd::SaveCopyOfDocument { document: Some(board_document()), path: copy.display().to_string(), options: None });
    let refused = |reply: &[u8]| response_status_code(reply) == Some(ApiStatusCode::AsBadRequest as i32);
    let newcomer = persistent_client(&path);
    let at_the_door = |client: &super::tests::PersistentClient, bytes: Vec<u8>| {
        let (answer, wait) = std::sync::mpsc::channel();
        client.send.send((bytes, answer)).expect("the client thread runs");
        wait.recv_timeout(std::time::Duration::from_secs(2)).expect("the host answers while the app does not poll")
    };
    let documents = request_bytes(&token, "script", &cmd::GetOpenDocuments { r#type: ct::DocumentType::DoctypePcb as i32 });
    assert!(refused(&at_the_door(&origin, documents)), "the session of the original project is refused at the door");
    assert!(refused(&at_the_door(&newcomer, save())), "a new connection is refused at the door");
    assert!(!copy.exists(), "no copy of a document was written");
    s.api_practice(false);
    assert!(refused(&newcomer.request(&mut s, save())), "a request that reached the queue is refused when the app polls");
    assert!(!copy.exists());
    drop(newcomer);
    s.take_api();
    s.api_practice(true);
    s.leave_tour();
    let reply = origin.request(&mut s, request_bytes(&token, "script", &cmd::EndCommit { header: header(), id: Some(commit), action: cmd::CommitAction::CmaDrop as i32, message: String::new() }));
    assert_eq!(response_status_code(&reply), Some(ApiStatusCode::AsOk as i32), "the original session kept its open commit");
    assert_eq!(std::fs::read(directory.join("pic_programmer.kicad_pcb")).unwrap(), board, "the board file is as it was");
    drop(origin);
    let _ = std::fs::remove_dir_all(&directory);
}
