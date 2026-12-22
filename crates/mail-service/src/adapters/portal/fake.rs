//! A fake file chooser portal on a private bus (a `dbus-daemon` of its own
//! whose config lists no service directories: nothing is activated on it,
//! and no display or session variables reach it). `OpenFile` and `SaveFile`
//! answer with the URIs the test set, a cancel, or never (a chooser left
//! open); the `Response` goes out before the call's reply, on the path the
//! `handle_token` names, as the real portal does.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use zbus::message::Header;
use zbus::{Connection, interface};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use super::{NAME, PATH, REQUEST, request_path};

pub struct PrivateBus {
    child: Child,
    pub address: String,
    _dir: tempfile::TempDir,
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// None without a `dbus-daemon` on PATH.
pub fn private_bus() -> Option<PrivateBus> {
    let dir = tempfile::tempdir().unwrap();
    let conf = dir.path().join("bus.conf");
    let config = format!(
        "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \
         \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\
         <busconfig><type>session</type><listen>unix:dir={}</listen>\
         <auth>EXTERNAL</auth><policy context=\"default\">\
         <allow send_destination=\"*\"/><allow receive_sender=\"*\"/><allow own=\"*\"/></policy></busconfig>",
        dir.path().display()
    );
    std::fs::write(&conf, config).unwrap();
    let mut child = Command::new("dbus-daemon")
        .arg(format!("--config-file={}", conf.display()))
        .args(["--nofork", "--print-address=1"])
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env_remove("HYPRLAND_INSTANCE_SIGNATURE")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut line = String::new();
    BufReader::new(child.stdout.take()?)
        .read_line(&mut line)
        .ok()?;
    Some(PrivateBus {
        child,
        address: line.trim().to_owned(),
        _dir: dir,
    })
}

#[derive(Clone, Debug)]
pub enum Answer {
    Uris(Vec<String>),
    Cancel,
    Fail,
}

/// One call: the method, the title and the options a test looks at.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    pub method: String,
    pub title: String,
    pub multiple: bool,
    pub directory: bool,
    pub name: String,
    pub folder: String,
}

struct Fake {
    answer: Arc<Mutex<Answer>>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

fn string(o: &HashMap<String, OwnedVariant>, k: &str) -> String {
    o.get(k)
        .and_then(|v| String::try_from(v.try_clone().ok()?).ok())
        .unwrap_or_default()
}

impl Fake {
    async fn answer(
        &self,
        method: &str,
        hdr: &Header<'_>,
        conn: &Connection,
        title: String,
        o: HashMap<String, OwnedVariant>,
    ) -> OwnedObjectPath {
        let flag = |k: &str| {
            o.get(k)
                .and_then(|v| bool::try_from(v).ok())
                .unwrap_or(false)
        };
        let folder = o
            .get("current_folder")
            .and_then(|v| Vec::<u8>::try_from(v.try_clone().ok()?).ok())
            .map(|b| String::from_utf8_lossy(b.strip_suffix(&[0]).unwrap_or(&b)).into_owned())
            .unwrap_or_default();
        self.asked.lock().unwrap().push(Asked {
            method: method.into(),
            title,
            multiple: flag("multiple"),
            directory: flag("directory"),
            name: string(&o, "current_name"),
            folder,
        });
        let token = string(&o, "handle_token");
        let sender = hdr.sender().map(|s| s.to_string()).unwrap_or_default();
        let path = request_path(&sender, &token);
        let (code, uris) = match self.answer.lock().unwrap().clone() {
            Answer::Uris(u) => (0u32, u),
            Answer::Cancel => (1, Vec::new()),
            Answer::Fail => (2, Vec::new()),
        };
        let mut results: HashMap<&str, Variant> = HashMap::new();
        if code == 0 {
            results.insert("uris", Variant::from(uris));
        }
        conn.emit_signal(
            Some(sender.as_str()),
            path.as_str(),
            REQUEST,
            "Response",
            &(code, results),
        )
        .await
        .expect("fake portal: Response");
        OwnedObjectPath::try_from(path).unwrap()
    }
}

#[interface(name = "org.freedesktop.portal.FileChooser")]
impl Fake {
    #[zbus(name = "OpenFile")]
    async fn open_file(
        &self,
        #[zbus(header)] hdr: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        _parent: String,
        title: String,
        options: HashMap<String, OwnedVariant>,
    ) -> OwnedObjectPath {
        self.answer("OpenFile", &hdr, conn, title, options).await
    }

    #[zbus(name = "SaveFile")]
    async fn save_file(
        &self,
        #[zbus(header)] hdr: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        _parent: String,
        title: String,
        options: HashMap<String, OwnedVariant>,
    ) -> OwnedObjectPath {
        self.answer("SaveFile", &hdr, conn, title, options).await
    }
}

pub struct FakePortal {
    _conn: Connection,
    answer: Arc<Mutex<Answer>>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl FakePortal {
    pub async fn start(address: &str, answer: Answer) -> FakePortal {
        let answer = Arc::new(Mutex::new(answer));
        let asked = Arc::new(Mutex::new(Vec::new()));
        let fake = Fake {
            answer: answer.clone(),
            asked: asked.clone(),
        };
        let conn = zbus::connection::Builder::address(address)
            .serve_at(PATH, fake)
            .name(NAME)
            .build()
            .await
            .expect("fake portal: bus");
        FakePortal {
            _conn: conn,
            answer,
            asked,
        }
    }

    pub fn answer(&self, a: Answer) {
        *self.answer.lock().unwrap() = a;
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}
