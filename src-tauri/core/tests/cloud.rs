//! The Cloud backups card, from the commands of the interface to a GarlicSaves
//! of the tests: list, upload, download, restore, delete.
use gte_core::app::{App, Places};
use gte_core::files;
use gte_core::testing::TestHost;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};

const OWNER: &str = "0011223344556677";
const TITLE: &str = "PPSA12345";

struct Backup { id: String, name: String, title: Value, ready: bool, data: Vec<u8> }

#[derive(Default)]
struct Server { address: String, member: bool, backups: Vec<Backup> }

fn serve(socket: TcpStream, server: &Mutex<Server>) {
    let mut socket = BufReader::new(socket);
    let (mut head, mut line) = (String::new(), String::new());
    while socket.read_line(&mut line).unwrap() > 2 { head.push_str(&std::mem::take(&mut line)); }
    let header = |name: &str| head.lines().find_map(|line| line.split_once(": ").filter(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.to_string())).unwrap_or_default();
    let mut body = vec![0; header("content-length").parse().unwrap_or(0)];
    socket.read_exact(&mut body).unwrap();
    let path = head.split(' ').nth(1).unwrap().to_string();
    let sent: Value = serde_json::from_slice(&body).unwrap_or_default();
    let id = sent["id"].as_str().unwrap_or_default().to_string();
    let mut server = server.lock().unwrap();
    let (mut status, mut answer) = (200, b"{}".to_vec());
    if let Some(id) = path.strip_prefix("/storage/") {
        let backup = server.backups.iter_mut().find(|backup| backup.id == id).unwrap();
        if head.starts_with("PUT") { backup.data = body; } else { answer.clone_from(&backup.data); }
    } else if header("x-worker-key") != "key" || header("x-installation-id") != "here" {
        (status, answer) = (401, br#"{"error":"Unknown installation."}"#.to_vec());
    } else {
        let reply = match path.trim_start_matches("/api/v1/cloud/") {
            "list" => json!({ "write": server.member, "backups": server.backups.iter().map(|backup| json!({ "id": backup.id, "name": backup.name, "title_id": backup.title,
                "size_bytes": backup.data.len(), "state": if backup.ready { "ready" } else { "pending" }, "created_at": "2026-12-28T19:00:00Z" })).collect::<Vec<_>>() }),
            "start" => {
                let id = format!("{:032x}", server.backups.len() + 1);
                server.backups.push(Backup { id: id.clone(), name: sent["name"].as_str().unwrap().into(), title: sent["title_id"].clone(), ready: false, data: Vec::new() });
                json!({ "id": id, "part_size": 32 * 1024 * 1024, "urls": [format!("{}/storage/{id}", server.address)] })
            }
            "finish" => { server.backups.iter_mut().find(|backup| backup.id == id).unwrap().ready = true; json!({ "ok": true }) }
            "download" => json!({ "url": format!("{}/storage/{id}", server.address) }),
            "delete" => { server.backups.retain(|backup| backup.id != id); json!({ "ok": true }) }
            other => panic!("unknown request {other}"),
        };
        answer = reply.to_string().into_bytes();
    }
    write!(socket.get_mut(), "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", answer.len()).unwrap();
    socket.get_mut().write_all(&answer).unwrap();
}

#[test]
fn the_card_goes_all_the_way() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    std::env::set_var("GTE_TEST_CLOUD", &address);
    let server = Arc::new(Mutex::new(Server { address: address.clone(), ..Server::default() }));
    let kept = server.clone();
    std::thread::spawn(move || for socket in listener.incoming() { serve(socket.unwrap(), &kept); });
    let root = files::real_path(files::temporary_folder(&std::env::temp_dir(), "gte-cloud-").unwrap()).unwrap();
    std::fs::create_dir_all(root.join("library")).unwrap();
    let host = Arc::new(TestHost::default());
    let app = App::new(Places { data: root.join("data"), documents: root.clone(), downloads: root.clone(), temp: root.join("temp"), library: root.join("library"), config: root.join("data/config.ini"),
        skins: root.join("Skins"), resources: Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), version: "0.7.0".into(), ..Places::default() }, host.clone());
    let call = |command: &str, options: Value| app.call(command, &[options]).map_err(|error| error.message);
    let list = || call("garlic:cloud-list", Value::Null).unwrap();

    // Nobody signed in, then a key that GarlicSaves refuses, then no membership.
    assert_eq!(list()["state"], "signedOut");
    assert_eq!(call("garlic:cloud-delete", json!("0".repeat(32))).unwrap_err(), "Sign in to GarlicSaves first.");
    let sign = |key: &str| {
        let mut settings = call("settings:get", Value::Null).unwrap();
        for (name, value) in [("serverUrl", address.as_str()), ("workerKey", key), ("installationId", "here")] { settings[name] = value.into(); }
        call("settings:set", settings).unwrap();
    };
    sign("old");
    assert_eq!((list()["state"].clone(), list()["error"].clone()), (json!("refused"), json!("Unknown installation.")));
    sign("key");
    assert_eq!((list()["state"].clone(), list()["write"].clone()), (json!("ok"), json!(false)));
    server.lock().unwrap().member = true;

    // A game of this PC goes up.
    let folder = root.join("library/Saves").join(OWNER).join(TITLE);
    std::fs::create_dir_all(&folder).unwrap();
    let mut image = vec![7; 70_000];
    image[0x800..0x808].copy_from_slice(b"pfsSKKey");
    std::fs::write(folder.join("SLOT1"), &image).unwrap();
    let storage = call("storage:state", Value::Null).unwrap()["root"].clone();
    let entry = call("storage:inventory", Value::Null).unwrap()["entries"][0].clone();
    let file = entry["files"][0]["file"].clone();
    call("save-editor:upload-cloud-selection", json!({ "entryId": entry["id"], "filename": file, "files": [{ "entryId": entry["id"], "filename": file }],
        "scope": { "owner": OWNER, "titleId": TITLE, "platform": "ps5" }, "storageRoot": storage, "localSource": "pc" })).unwrap();
    let backup = list()["backups"][0].clone();
    assert_eq!((backup["state"].clone(), backup["title_id"].clone()), (json!("ready"), json!(TITLE)));

    // It comes back as a file, and in the library after the save changed.
    host.answer_files(&[&root.join("mine.gsbackup")]);
    call("save-editor:download-cloud-backup", json!({ "backupId": backup["id"], "name": backup["name"] })).unwrap();
    assert_eq!(std::fs::read(root.join("mine.gsbackup")).unwrap(), server.lock().unwrap().backups[0].data);
    std::fs::write(folder.join("SLOT1"), vec![1; 70_000]).unwrap();
    let restored = call("save-editor:restore-cloud-selection", json!({ "backupId": backup["id"], "titleId": TITLE, "storageRoot": storage })).unwrap();
    assert_eq!((restored["saveCount"].clone(), restored["accountId"].clone()), (json!(1), json!(OWNER)));
    assert_eq!(std::fs::read(folder.join("SLOT1")).unwrap(), image);

    call("garlic:cloud-delete", backup["id"].clone()).unwrap();
    assert_eq!(list()["backups"], json!([]));
    app.close();
    let _ = files::remove_tree(&root);
}
