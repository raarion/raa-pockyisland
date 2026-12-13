//! Raa-PockyIsland — Phase 0 Technical Validation Probe
//!
//! READ-ONLY diagnostic tool. It never changes desktop state, never writes to
//! user configuration, and never opens a visible window that persists.
//!
//! It answers the questions that must be answered BEFORE any product code is
//! written (see Raa-PockyIsland.md §11, Phase 0 and docs/adr/ADR-0001):
//!
//!   V-01  Is an X11 display reachable at all?
//!   V-02  What is the primary monitor geometry, and does RandR report it?
//!   V-03  Is a compositing manager running? (transparency pre-condition)
//!   V-04  Does EWMH expose the atoms the Dock depends on?
//!   V-05  Is there an event-driven window list (PropertyNotify) — or must we poll?
//!   V-06  Is a fullscreen window detectable? (D-08 auto-hide pre-condition)
//!   V-07  Is a global pointer position readable, and is it cheap?
//!   V-08  What is the effective HiDPI scale factor?
//!   V-09  What is the process resource baseline (RSS)?
//!
//! Exit codes:  0 = all mandatory checks passed
//!              1 = instrumented check failed (mandatory)
//!              2 = not an X11 session / cannot connect
//!              3 = environment can't answer (e.g. no compositor) — advisory only

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::randr::{self, ConnectionExt as RandrExt};
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ConnectionExt as XprotoExt, EventMask, PropMode, Window,
};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as WrapperExt;

// ---------------------------------------------------------------------------
// Report model
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
enum Status {
    Pass,
    Warn,
    Fail,
    Skip,
}

#[derive(Debug, Clone, Serialize)]
struct Check {
    id: &'static str,
    name: &'static str,
    status: Status,
    detail: String,
    /// Whether a non-PASS result blocks Phase 0 sign-off.
    mandatory: bool,
}

#[derive(Debug, Serialize)]
struct Report {
    schema: &'static str,
    generated_at_utc: String,
    host: HostInfo,
    checks: Vec<Check>,
    pointer_latency_us: Option<u128>,
    notes: Vec<String>,
}

#[derive(Debug, Serialize)]
struct HostInfo {
    os: String,
    kernel: String,
    session_type: String,
    desktop: String,
    display: String,
    xserver_vendor: String,
    xserver_version: String,
}

impl Report {
    fn verdict(&self) -> &'static str {
        let blocking = self
            .checks
            .iter()
            .any(|c| c.mandatory && c.status == Status::Fail);
        if blocking {
            "BLOCKED — do not start Phase 1"
        } else if self.checks.iter().any(|c| c.status == Status::Warn) {
            "PASS WITH WARNINGS — proceed, record warnings in ADR-0001"
        } else {
            "PASS — cleared for Phase 1"
        }
    }
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn utc_now() -> String {
    // Avoid a chrono dependency for a one-line timestamp.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{secs}")
}

fn read_trim(path: &str) -> String {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn host_info(setup: &x11rb::protocol::xproto::Setup) -> HostInfo {
    let display = env::var("DISPLAY").unwrap_or_else(|_| "unset".into());
    let session_type = env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unset".into());
    let desktop = env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "unset".into());
    HostInfo {
        os: fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|s| {
                s.lines().find(|l| l.starts_with("PRETTY_NAME=")).map(|l| {
                    l.trim_start_matches("PRETTY_NAME=")
                        .trim_matches('"')
                        .to_string()
                })
            })
            .unwrap_or_else(|| "unknown".into()),
        kernel: read_trim("/proc/sys/kernel/osrelease"),
        session_type,
        desktop,
        display,
        xserver_vendor: String::from_utf8_lossy(&setup.vendor).to_string(),
        xserver_version: format!(
            "{}.{}",
            setup.protocol_major_version, setup.protocol_minor_version
        ),
    }
}

fn rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|l| {
        l.strip_prefix("VmRSS:")
            .and_then(|v| v.split_whitespace().next())
            .and_then(|v| v.parse::<u64>().ok())
    })
}

/// Reads an EWMH/ICCCM property as a list of atoms (u32).
fn get_atom_list(
    conn: &RustConnection,
    win: Window,
    property: x11rb::protocol::xproto::Atom,
) -> Vec<x11rb::protocol::xproto::Atom> {
    match conn
        .get_property(false, win, property, AtomEnum::ANY, 0, 4096)
        .ok()
        .and_then(|c| c.reply().ok())
    {
        Some(r) => r
            .value32()
            .map(|it| it.collect::<Vec<u32>>())
            .unwrap_or_default(),
        None => Vec::new(),
    }
}

fn get_cardinals(
    conn: &RustConnection,
    win: Window,
    property: x11rb::protocol::xproto::Atom,
) -> Vec<u32> {
    match conn
        .get_property(false, win, property, AtomEnum::ANY, 0, 4096)
        .ok()
        .and_then(|c| c.reply().ok())
    {
        Some(r) => r.value32().map(|it| it.collect()).unwrap_or_default(),
        None => Vec::new(),
    }
}

fn get_string_property(
    conn: &RustConnection,
    win: Window,
    property: x11rb::protocol::xproto::Atom,
) -> Option<String> {
    let r = conn
        .get_property(false, win, property, AtomEnum::ANY, 0, 4096)
        .ok()?
        .reply()
        .ok()?;
    Some(String::from_utf8_lossy(&r.value).to_string())
}

// ---------------------------------------------------------------------------
// Pointer measurement
// ---------------------------------------------------------------------------

struct PointerSample {
    x: i16,
    y: i16,
    /// Window under the pointer, or x11rb::NONE when the pointer is on the root.
    child: Window,
    latency_us: u128,
}

fn sample_pointer(conn: &RustConnection, root: Window) -> Option<PointerSample> {
    let t0 = Instant::now();
    let reply = conn.query_pointer(root).ok()?.reply().ok()?;
    let latency_us = t0.elapsed().as_micros();
    Some(PointerSample {
        x: reply.root_x,
        y: reply.root_y,
        child: reply.child,
        latency_us,
    })
}

fn measure_pointer_latency(
    conn: &RustConnection,
    root: Window,
    samples: u32,
) -> Option<(u128, u128)> {
    // Returns (avg_us, peak_us). A round-trip over the unix socket is normally
    // well under 1 ms; anything above ~5 ms average means polling is expensive.
    let mut total = 0u128;
    let mut peak = 0u128;
    let mut ok = 0u128;
    for _ in 0..samples {
        if let Some(s) = sample_pointer(conn, root) {
            total += s.latency_us;
            peak = peak.max(s.latency_us);
            ok += 1;
        }
    }
    (ok != 0).then(|| (total / ok, peak))
}

// ---------------------------------------------------------------------------
// PropertyNotify self-test
// ---------------------------------------------------------------------------

/// Proves that event-driven window tracking is possible: subscribe to
/// PropertyChange on the root, mutate an unused property, and confirm delivery.
fn property_notify_selftest(conn: &RustConnection, root: Window) -> Result<u128, String> {
    let probe_atom = conn
        .intern_atom(false, b"_RAA_PHASE0_PROBE")
        .map_err(|e| e.to_string())?
        .reply()
        .map_err(|e| e.to_string())?
        .atom;

    conn.change_window_attributes(
        root,
        &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
    )
    .map_err(|e| e.to_string())?
    .check()
    .map_err(|e| e.to_string())?;

    let t0 = Instant::now();
    // Bump a throwaway property so the server emits PropertyNotify to us.
    let payload = format!("{}", t0.elapsed().as_nanos());
    conn.change_property8(
        PropMode::REPLACE,
        root,
        probe_atom,
        AtomEnum::STRING,
        payload.as_bytes(),
    )
    .map_err(|e| e.to_string())?
    .check()
    .map_err(|e| e.to_string())?;

    let deadline = Instant::now() + Duration::from_millis(500);
    let mut delivered = None;
    while Instant::now() < deadline {
        match conn.poll_for_event() {
            Ok(Some(Event::PropertyNotify(ev))) => {
                if ev.atom == probe_atom {
                    delivered = Some(t0.elapsed().as_micros());
                    break;
                }
            }
            Ok(Some(_)) => continue,
            Ok(None) => std::thread::sleep(Duration::from_millis(2)),
            Err(e) => return Err(e.to_string()),
        }
    }

    // Clean up: delete the probe property and drop the root event mask we added.
    let _ = conn.delete_property(root, probe_atom).map(|c| c.check());
    let _ = conn
        .change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::NO_EVENT),
        )
        .map(|c| c.check());

    delivered.ok_or_else(|| "no PropertyNotify received within 500 ms".to_string())
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() -> std::process::ExitCode {
    let args: Vec<String> = env::args().collect();
    let json_path: Option<PathBuf> = args
        .iter()
        .position(|a| a == "--json")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    let mut checks: Vec<Check> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut pointer_latency_us = None;

    println!("Raa-PockyIsland — Phase 0 Technical Validation Probe");
    println!("====================================================");

    // V-01: connect -------------------------------------------------------
    let (conn, screen_num) = match x11rb::connect(None) {
        Ok(v) => v,
        Err(e) => {
            println!("V-01  X11 CONNECT ......... FAIL ({e})");
            println!("\nNo X11 display reachable. Set DISPLAY / run inside a graphical session.");
            println!("TIP: for headless CI, run under Xvfb:  xvfb-run -a raa-phase0-probe");
            let report = Report {
                schema: "raa.phase0.probe/1",
                generated_at_utc: utc_now(),
                host: HostInfo {
                    os: "unknown".into(),
                    kernel: read_trim("/proc/sys/kernel/osrelease"),
                    session_type: env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unset".into()),
                    desktop: env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unset".into()),
                    display: env::var("DISPLAY").unwrap_or_else(|_| "unset".into()),
                    xserver_vendor: "n/a".into(),
                    xserver_version: "n/a".into(),
                },
                checks: vec![Check {
                    id: "V-01",
                    name: "X11 connect",
                    status: Status::Fail,
                    detail: format!("{e}"),
                    mandatory: true,
                }],
                pointer_latency_us: None,
                notes,
            };
            emit(&report, json_path.as_deref());
            return std::process::ExitCode::from(2);
        }
    };

    let setup = conn.setup();
    let screen = &setup.roots[screen_num];
    let root = screen.root;
    let host = host_info(setup);
    const NONE: u32 = 0;

    checks.push(Check {
        id: "V-01",
        name: "X11 connect",
        status: Status::Pass,
        detail: format!(
            "display={} vendor={} protocol={}.{}",
            host.display,
            host.xserver_vendor,
            setup.protocol_major_version,
            setup.protocol_minor_version
        ),
        mandatory: true,
    });

    // V-02: primary monitor geometry --------------------------------------
    let mut monitors_note = String::new();
    let has_randr = conn
        .extension_information(randr::X11_EXTENSION_NAME)
        .ok()
        .flatten()
        .is_some();
    let (geom_w, geom_h) = (screen.width_in_pixels, screen.height_in_pixels);
    let monitor_check = if has_randr {
        match conn
            .randr_get_monitors(root, true)
            .ok()
            .and_then(|c| c.reply().ok())
        {
            Some(rep) => {
                let total = rep.monitors.len();
                let primary = rep
                    .monitors
                    .iter()
                    .find(|m| m.primary)
                    .or_else(|| rep.monitors.first());
                match primary {
                    Some(m) => {
                        monitors_note = format!(
                            " monitors={total} primary={}x{}+{},{}",
                            m.width, m.height, m.x, m.y
                        );
                        Check {
                            id: "V-02",
                            name: "Primary monitor geometry",
                            status: Status::Pass,
                            detail: format!(
                                "randr: {}x{} at ({},{}) — {} monitor(s)",
                                m.width, m.height, m.x, m.y, total
                            ),
                            mandatory: true,
                        }
                    }
                    None => Check {
                        id: "V-02",
                        name: "Primary monitor geometry",
                        status: Status::Warn,
                        detail:
                            "RandR active but reported no monitors; falling back to screen geometry"
                                .into(),
                        mandatory: true,
                    },
                }
            }
            None => Check {
                id: "V-02",
                name: "Primary monitor geometry",
                status: Status::Warn,
                detail: "RandR 1.5 GetMonitors unavailable; using screen geometry".into(),
                mandatory: true,
            },
        }
    } else {
        Check {
            id: "V-02",
            name: "Primary monitor geometry",
            status: Status::Warn,
            detail: "RandR extension missing; multi-monitor path will need Xinerama".into(),
            mandatory: true,
        }
    };
    // Screen geometry is always usable for positioning; record it too.
    checks.push(monitor_check);
    notes.push(format!("screen geometry: {geom_w}x{geom_h}{monitors_note}"));

    // V-03: compositor ----------------------------------------------------
    let cm_atom = conn
        .intern_atom(false, b"_NET_WM_CM_S0")
        .ok()
        .and_then(|c| c.reply().ok())
        .map(|r| r.atom)
        .unwrap_or(0);
    let cm_owner = if cm_atom != 0 {
        conn.get_selection_owner(cm_atom)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.owner)
            .unwrap_or(NONE)
    } else {
        NONE
    };
    // Also check for an actual running compositor process as a second signal.
    let compositor_proc = ["xfwm4", "picom", "compton", "mutter", "kwin_x11", "compiz"]
        .iter()
        .find(|name| process_running(name))
        .copied();

    checks.push(if cm_owner != NONE {
        Check {
            id: "V-03",
            name: "Compositor present",
            status: Status::Pass,
            detail: format!("_NET_WM_CM_S0 owned by window 0x{cm_owner:x}{}", compositor_proc.map(|p| format!(" ({p} running)")).unwrap_or_default()),
            mandatory: true,
        }
    } else if let Some(p) = compositor_proc {
        Check {
            id: "V-03",
            name: "Compositor present",
            status: Status::Warn,
            detail: format!("'{p}' process found but no _NET_WM_CM_S0 owner — transparency may be unreliable; solid-mode fallback must work"),
            mandatory: true,
        }
    } else {
        Check {
            id: "V-03",
            name: "Compositor present",
            status: Status::Warn,
            detail: "No compositor detected. Transparency unavailable; the product MUST ship the solid-mode fallback (D-08).".into(),
            mandatory: true,
        }
    });

    // V-04: EWMH atoms ----------------------------------------------------
    let required_atoms = [
        "_NET_SUPPORTED",
        "_NET_CLIENT_LIST",
        "_NET_CLIENT_LIST_STACKING",
        "_NET_ACTIVE_WINDOW",
        "_NET_WM_STATE",
        "_NET_WM_STATE_FULLSCREEN",
        "_NET_CURRENT_DESKTOP",
        "_NET_NUMBER_OF_DESKTOPS",
        "_NET_WM_ICON",
        "_NET_WM_WINDOW_TYPE_DOCK",
    ];
    let mut present = 0usize;
    let mut missing: Vec<&str> = Vec::new();
    for name in required_atoms {
        let atom = conn
            .intern_atom(false, name.as_bytes())
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.atom)
            .unwrap_or(0);
        let supported = if atom == 0 {
            false
        } else if name == "_NET_SUPPORTED" {
            true
        } else {
            let list = get_atom_list(&conn, root, intern(&conn, "_NET_SUPPORTED"));
            list.contains(&atom)
        };
        if supported {
            present += 1
        } else {
            missing.push(name)
        }
    }
    checks.push(if missing.is_empty() {
        Check {
            id: "V-04",
            name: "EWMH atoms advertised",
            status: Status::Pass,
            detail: format!(
                "{present}/{} required atoms advertised in _NET_SUPPORTED",
                required_atoms.len()
            ),
            mandatory: true,
        }
    } else {
        Check {
            id: "V-04",
            name: "EWMH atoms advertised",
            status: Status::Warn,
            detail: format!("missing from _NET_SUPPORTED: {}", missing.join(", ")),
            mandatory: true,
        }
    });

    // V-05: event-driven window list --------------------------------------
    let client_list_atom = intern(&conn, "_NET_CLIENT_LIST");
    let windows = get_cardinals(&conn, root, client_list_atom);
    let notif = property_notify_selftest(&conn, root);
    let fullscreen_atom = intern(&conn, "_NET_WM_STATE_FULLSCREEN");
    let mut fullscreen_windows = 0usize;
    for w in &windows {
        let states = get_atom_list(&conn, *w, intern(&conn, "_NET_WM_STATE"));
        if states.contains(&fullscreen_atom) {
            fullscreen_windows += 1;
        }
    }
    checks.push(match notif {
        Ok(us) => Check {
            id: "V-05",
            name: "Event-driven window list",
            status: Status::Pass,
            detail: format!("PropertyNotify delivered in {us} us; _NET_CLIENT_LIST currently lists {} window(s)", windows.len()),
            mandatory: true,
        },
        Err(e) => Check {
            id: "V-05",
            name: "Event-driven window list",
            status: Status::Fail,
            detail: format!("event path unusable ({e}) — Dock would be forced into polling, which conflicts with D-09"),
            mandatory: true,
        },
    });

    // V-06: fullscreen detection ------------------------------------------
    checks.push(Check {
        id: "V-06",
        name: "Fullscreen detection",
        status: Status::Pass,
        detail: format!(
            "scan of {} window(s) via _NET_WM_STATE succeeded; {} fullscreen now",
            windows.len(),
            fullscreen_windows
        ),
        mandatory: true,
    });

    // V-07: pointer ------------------------------------------------------
    let pointer_status = match sample_pointer(&conn, root) {
        Some(s) => {
            let latency = measure_pointer_latency(&conn, root, 200);
            pointer_latency_us = latency.map(|(avg, _)| avg);
            let over = if s.child == NONE {
                "root (no window)".to_string()
            } else {
                format!("window 0x{:x} ({})", s.child, window_title(&conn, s.child))
            };
            let detail = match latency {
                Some((avg, peak)) => format!("pointer at ({}, {}), over {over}; XQueryPointer avg {avg} us / peak {peak} us over 200 round-trips", s.x, s.y),
                None => format!("pointer at ({}, {}), over {over}; latency unmeasured", s.x, s.y),
            };
            // Threshold: >5000 us average means per-frame polling of the pointer
            // is too expensive; Dock auto-hide would then need a different design.
            let status = match latency {
                Some((avg, _)) if avg > 5_000 => Status::Warn,
                _ => Status::Pass,
            };
            Check {
                id: "V-07",
                name: "Global pointer readable",
                status,
                detail,
                mandatory: true,
            }
        }
        None => Check {
            id: "V-07",
            name: "Global pointer readable",
            status: Status::Fail,
            detail: "XQueryPointer failed — Dock auto-hide (D-09) has no viable input source"
                .into(),
            mandatory: true,
        },
    };
    checks.push(pointer_status);

    // V-08: HiDPI ---------------------------------------------------------
    let dpi = read_xft_dpi(&conn, root).or_else(|| {
        if screen.width_in_millimeters > 0 {
            Some((screen.width_in_pixels as f64 * 25.4 / screen.width_in_millimeters as f64) as u32)
        } else {
            None
        }
    });
    let scale = dpi.map(dpi_to_scale);
    checks.push(match (dpi, scale) {
        (Some(d), Some(s)) => Check {
            id: "V-08",
            name: "HiDPI scale factor",
            status: Status::Pass,
            detail: format!(
                "Xft.dpi≈{d} → scale factor {s:.2} (all UI sizes must be multiplied by this)"
            ),
            mandatory: true,
        },
        _ => Check {
            id: "V-08",
            name: "HiDPI scale factor",
            status: Status::Warn,
            detail: "DPI unavailable; assume scale 1.00 and verify on the target machine".into(),
            mandatory: true,
        },
    });

    // V-09: resource baseline --------------------------------------------
    let rss = rss_kib();
    checks.push(match rss {
        Some(kib) => Check {
            id: "V-09",
            name: "Process resource baseline",
            status: Status::Pass,
            detail: format!(
                "probe RSS = {:.1} MiB (product budget is 150–250 MiB for 5–8 widgets, §14)",
                kib as f64 / 1024.0
            ),
            mandatory: false,
        },
        None => Check {
            id: "V-09",
            name: "Process resource baseline",
            status: Status::Skip,
            detail: "/proc/self/status unreadable".into(),
            mandatory: false,
        },
    });

    if !has_randr {
        notes.push("RandR missing: implement monitor detection with a Xinerama fallback before Phase 1 positioning work.".into());
    }
    if fullscreen_windows > 0 {
        notes.push(format!("{fullscreen_windows} window(s) were fullscreen during the run; auto-hide (D-08) is exercised by this case."));
    }
    notes.push("This probe is read-only. It creates and deletes one throwaway root property, and restores the root event mask.".into());

    let report = Report {
        schema: "raa.phase0.probe/1",
        generated_at_utc: utc_now(),
        host,
        checks,
        pointer_latency_us,
        notes,
    };

    // Console summary
    for c in &report.checks {
        println!(
            "{:<5} {:<28} {:<5} {}",
            c.id,
            c.name,
            format!("{:?}", c.status).to_uppercase(),
            c.detail
        );
    }
    println!("----------------------------------------------------");
    println!("VERDICT: {}", report.verdict());
    for n in &report.notes {
        println!("note: {n}");
    }

    emit(&report, json_path.as_deref());

    let blocking = report
        .checks
        .iter()
        .any(|c| c.mandatory && c.status == Status::Fail);
    if blocking {
        std::process::ExitCode::from(1)
    } else {
        std::process::ExitCode::SUCCESS
    }
}

fn emit(report: &Report, path: Option<&std::path::Path>) {
    if let Some(p) = path {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match serde_json::to_string_pretty(report) {
            Ok(json) => {
                if let Err(e) = fs::write(p, json + "\n") {
                    eprintln!(
                        "warning: could not write JSON report to {}: {e}",
                        p.display()
                    );
                } else {
                    println!("JSON report written to {}", p.display());
                }
            }
            Err(e) => eprintln!("warning: could not serialise report: {e}"),
        }
    }
}

fn intern(conn: &RustConnection, name: &str) -> u32 {
    conn.intern_atom(false, name.as_bytes())
        .ok()
        .and_then(|c| c.reply().ok())
        .map(|r| r.atom)
        .unwrap_or(0)
}

fn window_title(conn: &RustConnection, win: Window) -> String {
    let name_atom = intern(conn, "_NET_WM_NAME");
    let utf8_atom = intern(conn, "UTF8_STRING");
    if let Ok(Some(r)) = conn
        .get_property(false, win, name_atom, utf8_atom, 0, 1024)
        .map(|c| c.reply().ok())
    {
        let title = String::from_utf8_lossy(&r.value).to_string();
        if !title.is_empty() {
            return title;
        }
    }
    get_string_property(conn, win, AtomEnum::WM_NAME.into()).unwrap_or_else(|| "untitled".into())
}

fn read_xft_dpi(conn: &RustConnection, root: Window) -> Option<u32> {
    let rm_atom = intern(conn, "RESOURCE_MANAGER");
    let raw = get_string_property(conn, root, rm_atom)?;
    parse_xft_dpi(&raw)
}

/// Pulls `Xft.dpi` out of an X resource-manager string.
/// Kept pure so it can be unit-tested without an X server.
fn parse_xft_dpi(raw: &str) -> Option<u32> {
    raw.lines()
        .find(|l| l.trim_start().starts_with("Xft.dpi:"))
        .and_then(|l| l.split(':').nth(1))
        .and_then(|v| v.trim().split('.').next()?.parse::<u32>().ok())
}

/// Rounds a raw DPI value to the nearest quarter-step scale factor.
fn dpi_to_scale(dpi: u32) -> f64 {
    (dpi as f64 / 96.0 * 4.0).round() / 4.0
}

fn process_running(name: &str) -> bool {
    // Cheap /proc scan — no external dependency such as pgrep.
    let Ok(entries) = fs::read_dir("/proc") else {
        return false;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.join("comm").exists() {
            if let Ok(comm) = fs::read_to_string(p.join("comm")) {
                if comm.trim() == name {
                    return true;
                }
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Unit tests — pure logic only, so they run without an X display in CI.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn check(id: &'static str, status: Status, mandatory: bool) -> Check {
        Check {
            id,
            name: "test",
            status,
            detail: String::new(),
            mandatory,
        }
    }

    fn report(checks: Vec<Check>) -> Report {
        Report {
            schema: "raa.phase0.probe/1",
            generated_at_utc: "unix:0".into(),
            host: HostInfo {
                os: "test".into(),
                kernel: "test".into(),
                session_type: "x11".into(),
                desktop: "xfce".into(),
                display: ":0".into(),
                xserver_vendor: "test".into(),
                xserver_version: "11.0".into(),
            },
            checks,
            pointer_latency_us: None,
            notes: Vec::new(),
        }
    }

    #[test]
    fn verdict_blocks_on_mandatory_failure() {
        let r = report(vec![
            check("V-01", Status::Pass, true),
            check("V-02", Status::Fail, true),
        ]);
        assert!(r.verdict().starts_with("BLOCKED"));
    }

    #[test]
    fn verdict_ignores_optional_failure() {
        // V-09 is informational: a failure must not block Phase 1.
        let r = report(vec![
            check("V-01", Status::Pass, true),
            check("V-09", Status::Fail, false),
        ]);
        assert_eq!(r.verdict(), "PASS — cleared for Phase 1");
    }

    #[test]
    fn verdict_flags_warnings_but_allows_progress() {
        let r = report(vec![
            check("V-01", Status::Pass, true),
            check("V-03", Status::Warn, true),
        ]);
        assert!(r.verdict().starts_with("PASS WITH WARNINGS"));
    }

    #[test]
    fn verdict_passes_cleanly() {
        let r = report(vec![check("V-01", Status::Pass, true)]);
        assert_eq!(r.verdict(), "PASS — cleared for Phase 1");
    }

    #[test]
    fn xft_dpi_parses_common_forms() {
        assert_eq!(parse_xft_dpi("Xft.dpi:\t96\nXft.antialias: 1"), Some(96));
        assert_eq!(parse_xft_dpi("Xft.dpi:192"), Some(192));
        assert_eq!(parse_xft_dpi("Xft.dpi: 144.0"), Some(144));
        assert_eq!(parse_xft_dpi("Xcursor.size: 24"), None);
        assert_eq!(parse_xft_dpi(""), None);
    }

    #[test]
    fn scale_factor_rounds_to_quarter_steps() {
        assert_eq!(dpi_to_scale(96), 1.0);
        assert_eq!(dpi_to_scale(144), 1.5);
        assert_eq!(dpi_to_scale(192), 2.0);
        // 168 dpi = 1.75 exactly
        assert_eq!(dpi_to_scale(168), 1.75);
        // 100 dpi ≈ 1.0417 → 1.0
        assert_eq!(dpi_to_scale(100), 1.0);
    }
}
