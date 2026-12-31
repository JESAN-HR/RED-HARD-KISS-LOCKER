//! Guest-only scripted prompt and synthetic profile producer. Never shipped in the DEB.
#[cfg(target_os = "linux")]
fn main() {
    use locker::{guard, launcher::Launcher};
    use std::{
        fs,
        io::{Read, Write},
        os::unix::net::{UnixListener, UnixStream},
        path::Path,
    };
    let mode = std::env::args().nth(1).unwrap();
    let uid = std::os::unix::fs::MetadataExt::uid(&fs::metadata("/proc/self").unwrap());
    if mode == "fixture" {
        let mut profile = Launcher::new("guest-kiss-only").unwrap();
        let mut v = serde_json::to_value(&profile).unwrap();
        v["targets"] = serde_json::json!([
            "/snap/bin/firefox",
            "/snap/bin/brave",
            "/usr/bin/calculator",
            "/usr/bin/reader",
            "/usr/bin/snap",
            "/tmp/ignored"
        ]);
        profile = serde_json::from_value(v).unwrap();
        println!("{}", serde_json::to_string(&profile).unwrap());
        return;
    }
    assert!(uid == 20001 || uid == 20000);
    if mode == "prompt" {
        let path = format!("/run/user/{uid}/rhk-prompt.sock");
        let listener = UnixListener::bind(path).unwrap();
        for mut conn in listener.incoming().flatten() {
            guard::peer(&conn, 0).unwrap();
            let app = guard::receive(&conn, 160).unwrap();
            println!("Challenge {}", String::from_utf8_lossy(&app));
            let result = fs::read_to_string("/run/result").unwrap();
            let pin = match result.trim() {
                "approve" => "guest-kiss-only",
                "wrong" => "different-ubuntu-password",
                _ => "",
            };
            guard::send(&conn, pin.as_bytes()).unwrap();
            conn.set_read_timeout(Some(std::time::Duration::from_secs(60)))
                .unwrap();
            let mut b = [0];
            let _ = conn.read_exact(&mut b);
        }
    } else {
        let mut sock = UnixStream::connect(format!("/run/rhk-guard-{uid}/control")).unwrap();
        guard::peer(&sock, 0).unwrap();
        sock.set_read_timeout(Some(std::time::Duration::from_secs(60)))
            .unwrap();
        if mode == "report" {
            sock.write_all(b"?").unwrap();
            let r: guard::Report =
                serde_json::from_slice(&guard::receive(&sock, 16384).unwrap()).unwrap();
            println!("Active {:?}", r.watched);
            assert_eq!(r.watched.len(), 4);
        } else {
            let mut profile = Launcher::load(Path::new("/fixture")).unwrap();
            profile.remove(2).unwrap();
            sock.write_all(b"!").unwrap();
            guard::send(
                &sock,
                if mode == "remove" {
                    b"guest-kiss-only"
                } else {
                    b"wrong"
                },
            )
            .unwrap();
            guard::send(&sock, &serde_json::to_vec(&profile).unwrap()).unwrap();
            let mut reply = [0; 1];
            let _ = sock.read_exact(&mut reply);
            assert_eq!(reply == *b"1", mode == "remove");
        }
    }
}
#[cfg(not(target_os = "linux"))]
fn main() {}
