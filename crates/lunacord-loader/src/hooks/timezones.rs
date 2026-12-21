//! TimezoneDB proxy headers; no network work runs on the renderer UI thread.
use crate::ipc::{self, Msg, WireTimezone};
use lunacord_plugins::timezone_db::{HeaderZone, Zones};
use std::io::BufRead;
#[cfg(native_hooks)]
use std::sync::OnceLock;
#[cfg(native_hooks)]
use std::time::{Duration, Instant};
#[cfg(native_hooks)]
const RECONNECT: Duration = Duration::from_secs(2);
#[cfg(native_hooks)]
const RECONNECT_MAX: Duration = Duration::from_secs(30);
static DIRTY: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());
static AUTHORS_DIRTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn take_authors_dirty() -> bool {
    AUTHORS_DIRTY.swap(false, std::sync::atomic::Ordering::Relaxed)
}
pub fn take_dirty() -> Vec<u64> {
    std::mem::take(&mut *DIRTY.lock().unwrap_or_else(|e| e.into_inner()))
}
fn apply(model: &Zones, reset: bool, entries: &[WireTimezone], remove: &[u64]) {
    let rows: Vec<_> = entries
        .iter()
        .map(|row| HeaderZone {
            id: row.id,
            names: row.names.clone(),
            zone: row.zone.clone(),
            h24: row.h24,
        })
        .collect();
    let dirty = model.apply_remote(reset, &rows, remove);
    let mut queue = DIRTY.lock().unwrap_or_else(|e| e.into_inner());
    queue.extend(dirty);
    let over = queue.len().saturating_sub(256);
    queue.drain(..over);
}
fn read_pushes(reader: &mut impl BufRead, model: &Zones) -> String {
    loop {
        match ipc::read_line(reader) {
            Ok(Ok(ipc::Read1::Eof)) => return "closed".into(),
            Ok(Ok(ipc::Read1::Line(line))) => match ipc::decode_line(&line) {
                Ok(Msg::TimezonePush {
                    reset,
                    entries,
                    remove,
                    users,
                    remove_users,
                }) => {
                    if reset || !users.is_empty() || !remove_users.is_empty() {
                        AUTHORS_DIRTY.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    #[cfg(not(test))]
                    if !users.is_empty() {
                        static RECEIVED: std::sync::atomic::AtomicBool =
                            std::sync::atomic::AtomicBool::new(false);
                        if !RECEIVED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                            crate::log::Logger::from_env()
                                .log("timezone: author zones received from the proxy");
                        }
                    }
                    model.apply_users(
                        reset,
                        &users
                            .into_iter()
                            .map(|row| lunacord_plugins::timezone_db::UserZone {
                                user: row.user,
                                zone: row.zone,
                                h24: row.h24,
                            })
                            .collect::<Vec<_>>(),
                        &remove_users,
                    );
                    apply(model, reset, &entries, &remove);
                }
                Ok(_) => return "not a timezone.push".into(),
                Err(e) => return format!("bad line: {e}"),
            },
            Err(e) => return format!("read failed: {e}"),
            Ok(Err(e)) => return format!("bad line: {e}"),
        }
    }
}

#[cfg(native_hooks)]
fn subscribe_forever() {
    use std::io::{BufReader, Write};
    let model = lunacord_plugins::timezone_db::shared_zones();
    let mut pause = RECONNECT;
    let mut said = false;
    loop {
        let began = Instant::now();
        let Ok(name) = crate::pipe::current_pipe_name() else {
            return;
        };
        #[cfg(all(native_hooks, feature = "dll"))]
        if crate::worker::in_process().is_some() {
            return;
        }
        if let Ok(mut f) = crate::pipe::connect_waiting(&name)
            && let Ok(line) = ipc::encode_line(&Msg::TimezoneSub)
            && f.write_all(&line).and_then(|()| f.flush()).is_ok()
        {
            let why = read_pushes(&mut BufReader::new(f), &model);
            if !said || began.elapsed() > RECONNECT_MAX {
                crate::log::Logger::from_env()
                    .log(&format!("timezone: proxy subscription ended ({why})"));
                said = true;
            }
            apply(&model, true, &[], &[]);
            model.apply_users(true, &[], &[]);
            AUTHORS_DIRTY.store(true, std::sync::atomic::Ordering::Relaxed);
            if began.elapsed() > RECONNECT_MAX {
                pause = RECONNECT;
            }
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(RECONNECT_MAX);
    }
}

/// Starts the background subscription to the proxy's timezone model, once per process.
#[cfg(native_hooks)]
pub fn start() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        if let Err(e) = std::thread::Builder::new()
            .name("lunacord-timezone-sub".into())
            .spawn(subscribe_forever)
        {
            crate::log::Logger::from_env()
                .log(&format!("timezone: proxy subscription not started ({e})"));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proxy_wire_updates_put_and_remove_visible_old_message_clocks() {
        let model = Zones::default();
        let entry = WireTimezone {
            id: 42,
            names: vec!["Zonder_Zolat".into()],
            zone: "America/Argentina/Buenos_Aires".into(),
            h24: true,
        };
        let bytes = ipc::encode_line(&Msg::TimezonePush {
            reset: true,
            entries: vec![entry],
            remove: vec![],
            users: vec![],
            remove_users: vec![],
        })
        .unwrap();
        assert_eq!(
            read_pushes(&mut std::io::Cursor::new(bytes), &model),
            "closed"
        );
        let header = model.of_message(42).unwrap();
        assert_eq!(header.names, ["Zonder_Zolat"]);
        assert!(header.mark.text.starts_with("\u{25F7} "));
        assert!(take_dirty().contains(&42));
        let bytes = ipc::encode_line(&Msg::TimezonePush {
            reset: false,
            entries: vec![],
            remove: vec![42],
            users: vec![],
            remove_users: vec![],
        })
        .unwrap();
        read_pushes(&mut std::io::Cursor::new(bytes), &model);
        assert!(model.of_message(42).is_none());
        assert!(take_dirty().contains(&42));
    }
    #[test]
    fn author_only_push_works_without_message_rows_from_the_proxy() {
        let model = Zones::default();
        let line = ipc::encode_line(&Msg::TimezonePush {
            reset: true,
            entries: vec![],
            remove: vec![],
            users: vec![ipc::WireUserZone {
                user: 77,
                zone: "America/Argentina/Buenos_Aires".into(),
                h24: true,
            }],
            remove_users: vec![],
        })
        .unwrap();
        read_pushes(&mut std::io::Cursor::new(line), &model);
        assert!(model.of_author(77).is_some());
        assert!(model.of_message(999).is_none());
    }
}
